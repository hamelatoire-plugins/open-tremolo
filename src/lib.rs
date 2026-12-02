use nice_plug::prelude::*;
use nice_plug_egui::EguiEditorState;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};

mod editor;
pub mod lfo;
pub mod presets;
pub mod tremolo;
pub mod user_presets;

use lfo::{Division, Rate, Shape};
use tremolo::{BlockSettings, Mode, SampleSettings, Tremolo, MAX_CHANNELS, MAX_CROSSOVER_HZ, MIN_CROSSOVER_HZ};

/// The meters' floor, in dB.
pub const FLOOR_DB: f32 = -120.0;

pub fn gain_to_db(gain: f32) -> f32 {
    if gain > 0.0 {
        (20.0 * gain.log10()).max(FLOOR_DB)
    } else {
        FLOOR_DB
    }
}

/// What the audio thread hands to the editor.
pub struct Shared {
    /// The peak of each input and output channel since the editor last read it, in dB. The
    /// editor swaps them back to the floor, so peaks between frames aren't lost.
    pub input_peak: [AtomicF32; MAX_CHANNELS],
    pub output_peak: [AtomicF32; MAX_CHANNELS],
    /// The LFO's position in cycles at the end of the last block, as `f64` bits.
    pub position: AtomicU64,
    /// The gains as applied at the end of the last block, `[band][channel]`.
    pub gain: [[AtomicF32; 2]; 2],
    /// How far the harmonic mode is faded in.
    pub harmonic: AtomicF32,
    pub channels: AtomicUsize,
    /// The host's tempo, or 0 when it gives none.
    pub tempo: AtomicF32,
    pub playing: AtomicBool,
}

impl Default for Shared {
    fn default() -> Self {
        Self {
            input_peak: std::array::from_fn(|_| AtomicF32::new(FLOOR_DB)),
            output_peak: std::array::from_fn(|_| AtomicF32::new(FLOOR_DB)),
            position: AtomicU64::new(0.0f64.to_bits()),
            gain: std::array::from_fn(|_| std::array::from_fn(|_| AtomicF32::new(1.0))),
            harmonic: AtomicF32::new(0.0),
            channels: AtomicUsize::new(2),
            tempo: AtomicF32::new(0.0),
            playing: AtomicBool::new(false),
        }
    }
}

impl Shared {
    pub fn position(&self) -> f64 {
        f64::from_bits(self.position.load(Ordering::Relaxed))
    }
}

fn store_max(atomic: &AtomicF32, value: f32) {
    if value > atomic.load(Ordering::Relaxed) {
        atomic.store(value, Ordering::Relaxed);
    }
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeParam {
    #[id = "tremolo"]
    #[name = "Tremolo"]
    Tremolo,
    #[id = "pan"]
    #[name = "Auto-pan"]
    Pan,
}

impl ModeParam {
    pub fn mode(self) -> Mode {
        match self {
            Self::Tremolo => Mode::Tremolo,
            Self::Pan => Mode::Pan,
        }
    }
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShapeParam {
    #[id = "sine"]
    #[name = "Sine"]
    Sine,
    #[id = "triangle"]
    #[name = "Triangle"]
    Triangle,
    #[id = "square"]
    #[name = "Square"]
    Square,
    #[id = "saw_up"]
    #[name = "Saw up"]
    SawUp,
    #[id = "saw_down"]
    #[name = "Saw down"]
    SawDown,
    #[id = "random"]
    #[name = "Random"]
    Random,
}

impl ShapeParam {
    pub fn shape(self) -> Shape {
        match self {
            Self::Sine => Shape::Sine,
            Self::Triangle => Shape::Triangle,
            Self::Square => Shape::Square,
            Self::SawUp => Shape::SawUp,
            Self::SawDown => Shape::SawDown,
            Self::Random => Shape::Random,
        }
    }
}

#[derive(Enum, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DivisionParam {
    #[id = "8bar"]
    #[name = "8 bars"]
    Bars8,
    #[id = "4bar"]
    #[name = "4 bars"]
    Bars4,
    #[id = "2bar"]
    #[name = "2 bars"]
    Bars2,
    #[id = "1bar"]
    #[name = "1 bar"]
    Bar1,
    #[id = "2d"]
    #[name = "1/2 dotted"]
    HalfDotted,
    #[id = "2"]
    #[name = "1/2"]
    Half,
    #[id = "2t"]
    #[name = "1/2 triplet"]
    HalfTriplet,
    #[id = "4d"]
    #[name = "1/4 dotted"]
    QuarterDotted,
    #[id = "4"]
    #[name = "1/4"]
    Quarter,
    #[id = "4t"]
    #[name = "1/4 triplet"]
    QuarterTriplet,
    #[id = "8d"]
    #[name = "1/8 dotted"]
    EighthDotted,
    #[id = "8"]
    #[name = "1/8"]
    Eighth,
    #[id = "8t"]
    #[name = "1/8 triplet"]
    EighthTriplet,
    #[id = "16d"]
    #[name = "1/16 dotted"]
    SixteenthDotted,
    #[id = "16"]
    #[name = "1/16"]
    Sixteenth,
    #[id = "16t"]
    #[name = "1/16 triplet"]
    SixteenthTriplet,
    #[id = "32d"]
    #[name = "1/32 dotted"]
    ThirtySecondDotted,
    #[id = "32"]
    #[name = "1/32"]
    ThirtySecond,
    #[id = "32t"]
    #[name = "1/32 triplet"]
    ThirtySecondTriplet,
}

impl DivisionParam {
    pub fn division(self) -> Division {
        use DivisionParam as D;
        match self {
            D::Bars8 => Division::Bars8,
            D::Bars4 => Division::Bars4,
            D::Bars2 => Division::Bars2,
            D::Bar1 => Division::Bar1,
            D::HalfDotted => Division::HalfDotted,
            D::Half => Division::Half,
            D::HalfTriplet => Division::HalfTriplet,
            D::QuarterDotted => Division::QuarterDotted,
            D::Quarter => Division::Quarter,
            D::QuarterTriplet => Division::QuarterTriplet,
            D::EighthDotted => Division::EighthDotted,
            D::Eighth => Division::Eighth,
            D::EighthTriplet => Division::EighthTriplet,
            D::SixteenthDotted => Division::SixteenthDotted,
            D::Sixteenth => Division::Sixteenth,
            D::SixteenthTriplet => Division::SixteenthTriplet,
            D::ThirtySecondDotted => Division::ThirtySecondDotted,
            D::ThirtySecond => Division::ThirtySecond,
            D::ThirtySecondTriplet => Division::ThirtySecondTriplet,
        }
    }
}

#[derive(Params)]
pub struct TremoloParams {
    /// Whether the editor shows every control or only the main ones (ADR 0013). Saved with
    /// the session but not a parameter: it changes nothing in the sound.
    #[persist = "advanced_view"]
    pub advanced_view: Arc<AtomicBool>,
    /// The name of the user preset last loaded or saved, or empty (ADR 0014). Saved with the
    /// project but not a parameter: it changes nothing in the sound.
    #[persist = "user-preset"]
    pub user_preset: Arc<RwLock<String>>,
    #[id = "mode"]
    pub mode: EnumParam<ModeParam>,
    #[id = "shape"]
    pub shape: EnumParam<ShapeParam>,
    /// Lock the LFO's rate to the host's tempo instead of Hz.
    #[id = "sync"]
    pub sync: BoolParam,
    #[id = "rate"]
    pub rate: FloatParam,
    #[id = "division"]
    pub division: EnumParam<DivisionParam>,
    #[id = "depth"]
    pub depth: FloatParam,
    /// How much the jumps of the square, saws and random shape are rounded off.
    #[id = "smooth"]
    pub smooth: FloatParam,
    /// How far ahead the right channel's LFO runs, in degrees.
    #[id = "stereo_phase"]
    pub stereo_phase: FloatParam,
    /// Split the signal in two bands moving in opposite directions.
    #[id = "harmonic"]
    pub harmonic: BoolParam,
    #[id = "crossover"]
    pub crossover: FloatParam,
    #[id = "output"]
    pub output: FloatParam,
}

pub fn hz_to_string(v: f32) -> String {
    if v >= 1000.0 {
        format!("{:.2} kHz", v / 1000.0)
    } else {
        format!("{v:.0} Hz")
    }
}

fn string_to_hz(text: &str) -> Option<f32> {
    let t = text.trim().to_lowercase();
    if let Some(k) = t.strip_suffix("khz").or_else(|| t.strip_suffix('k')) {
        return k.trim().parse::<f32>().ok().map(|v| v * 1000.0);
    }
    t.trim_end_matches("hz").trim().parse().ok()
}

fn percent(name: &str, default: f32) -> FloatParam {
    FloatParam::new(name, default, FloatRange::Linear { min: 0.0, max: 1.0 })
        .with_smoother(SmoothingStyle::Linear(30.0))
        .with_unit("%")
        .with_value_to_string(formatters::v2s_f32_percentage(0))
        .with_string_to_value(formatters::s2v_f32_percentage())
}

impl Default for TremoloParams {
    fn default() -> Self {
        Self {
            advanced_view: Arc::new(AtomicBool::new(false)),
            user_preset: Arc::new(RwLock::new(String::new())),
            mode: EnumParam::new("Mode", ModeParam::Tremolo),
            shape: EnumParam::new("Shape", ShapeParam::Sine),
            sync: BoolParam::new("Sync", false),
            rate: FloatParam::new("Rate", 4.0, FloatRange::Skewed { min: 0.05, max: 30.0, factor: FloatRange::skew_factor(-2.0) })
                .with_unit(" Hz")
                .with_value_to_string(Arc::new(|v| if v < 1.0 { format!("{v:.3}") } else { format!("{v:.2}") })),
            division: EnumParam::new("Sync rate", DivisionParam::Eighth),
            depth: percent("Depth", 0.6),
            smooth: percent("Smooth", 0.1),
            stereo_phase: FloatParam::new("Stereo phase", 0.0, FloatRange::Linear { min: 0.0, max: 180.0 })
                .with_smoother(SmoothingStyle::Linear(50.0))
                .with_step_size(1.0)
                .with_unit("°"),
            harmonic: BoolParam::new("Harmonic", false),
            crossover: FloatParam::new(
                "Crossover",
                800.0,
                FloatRange::Skewed { min: MIN_CROSSOVER_HZ, max: MAX_CROSSOVER_HZ, factor: FloatRange::skew_factor(-1.5) },
            )
            .with_smoother(SmoothingStyle::Logarithmic(30.0))
            .with_value_to_string(Arc::new(hz_to_string))
            .with_string_to_value(Arc::new(string_to_hz)),
            output: FloatParam::new("Output", 0.0, FloatRange::Linear { min: -24.0, max: 12.0 })
                .with_smoother(SmoothingStyle::Linear(30.0))
                .with_step_size(0.1)
                .with_unit(" dB"),
        }
    }
}

impl TremoloParams {
    /// The names of the controls only the advanced view shows that are away from their
    /// defaults and change the sound, so the simple view can say so (ADR 0013). Smoothing only
    /// counts for the shapes with jumps in them, stereo phase only for the tremolo (the
    /// auto-pan ignores it), and the crossover only while the harmonic mode is on.
    pub fn hidden_changes(&self) -> Vec<&'static str> {
        fn changed<P: Param>(param: &P) -> bool {
            param.unmodulated_normalized_value() != param.default_normalized_value()
        }
        [
            ("Smooth", changed(&self.smooth) && self.shape.value().shape().uses_smoothing()),
            ("Stereo phase", changed(&self.stereo_phase) && self.mode.value() == ModeParam::Tremolo),
            ("Harmonic", changed(&self.harmonic)),
            ("Crossover", changed(&self.crossover) && self.harmonic.value()),
        ]
        .into_iter()
        .filter_map(|(name, changed)| changed.then_some(name))
        .collect()
    }

    pub fn lfo_rate(&self) -> Rate {
        if self.sync.value() {
            Rate::Sync(self.division.value().division())
        } else {
            Rate::Hz(self.rate.value())
        }
    }

    pub fn block_settings(&self) -> BlockSettings {
        BlockSettings {
            mode: self.mode.value().mode(),
            shape: self.shape.value().shape(),
            rate: self.lfo_rate(),
            harmonic: self.harmonic.value(),
        }
    }

    /// The settings as the knobs show them, unsmoothed, for the editor.
    pub fn sample_settings(&self) -> SampleSettings {
        SampleSettings {
            depth: self.depth.value(),
            smooth: self.smooth.value(),
            offset: self.stereo_phase.value() / 360.0,
            crossover_hz: self.crossover.value(),
            output_gain: util::db_to_gain(self.output.value()),
        }
    }

    /// The smoothed settings for the next sample, advancing every smoother by one.
    fn next_sample_settings(&self) -> SampleSettings {
        SampleSettings {
            depth: self.depth.smoothed.next(),
            smooth: self.smooth.smoothed.next(),
            offset: self.stereo_phase.smoothed.next() / 360.0,
            crossover_hz: self.crossover.smoothed.next(),
            output_gain: util::db_to_gain(self.output.smoothed.next()),
        }
    }
}

pub struct OpenTremolo {
    params: Arc<TremoloParams>,
    editor_state: Arc<EguiEditorState>,
    shared: Arc<Shared>,
    /// Created in `activate()`, once the sample rate is known.
    engine: Option<Tremolo>,
}

impl Default for OpenTremolo {
    fn default() -> Self {
        Self {
            params: Arc::new(TremoloParams::default()),
            editor_state: editor::default_state(),
            shared: Arc::new(Shared::default()),
            engine: None,
        }
    }
}

const fn layout(channels: u32) -> AudioIOLayout {
    AudioIOLayout {
        main_input_channels: NonZeroU32::new(channels),
        main_output_channels: NonZeroU32::new(channels),
        names: PortNames { layout: None, main_input: Some("Input"), main_output: Some("Output"), aux_inputs: &[], aux_outputs: &[] },
        ..AudioIOLayout::const_default()
    }
}

impl Plugin for OpenTremolo {
    const NAME: &'static str = "Open Tremolo";
    const VENDOR: &'static str = "hamelatoire";
    const URL: &'static str = "";
    const EMAIL: &'static str = "";
    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [AudioIOLayout] = &[layout(2), layout(1)];

    const SAMPLE_ACCURATE_AUTOMATION: bool = false;

    type Editor = editor::Editor;
    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> Arc<dyn Params> {
        self.params.clone()
    }

    fn editor(&mut self, _async_executor: AsyncExecutor<Self>) -> Option<Self::Editor> {
        editor::create(self.editor_state.clone(), self.params.clone(), self.shared.clone())
    }

    fn activate(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        context: &mut impl ActivateContext<Self>,
    ) -> bool {
        // Only gains and minimum-phase filters: nothing is delayed (ADR 0006).
        context.set_latency_samples(0);
        let mut engine = Tremolo::new(buffer_config.sample_rate);
        engine.set_block(&self.params.block_settings(), &lfo::Transport::default());
        engine.reset();
        self.engine = Some(engine);
        let channels = audio_io_layout.main_output_channels.map_or(2, |c| c.get() as usize);
        self.shared.channels.store(channels.min(MAX_CHANNELS), Ordering::Relaxed);
        true
    }

    fn reset(&mut self) {
        if let Some(engine) = self.engine.as_mut() {
            engine.reset();
        }
    }

    fn process(
        &mut self,
        buffer: &mut Buffer,
        _aux: &mut AuxiliaryBuffers,
        context: &mut impl ProcessContext<Self>,
    ) -> ProcessStatus {
        let Some(engine) = self.engine.as_mut() else {
            return ProcessStatus::Normal;
        };
        let params = &*self.params;
        let shared = &*self.shared;

        let transport = context.transport();
        let host = lfo::Transport { playing: transport.playing, tempo: transport.tempo, pos_beats: transport.pos_beats() };
        shared.tempo.store(host.tempo.unwrap_or(0.0) as f32, Ordering::Relaxed);
        shared.playing.store(host.playing, Ordering::Relaxed);
        engine.set_block(&params.block_settings(), &host);

        let mut input = [0.0; MAX_CHANNELS];
        let mut output = [0.0; MAX_CHANNELS];
        let mut in_peak = [0.0f32; MAX_CHANNELS];
        let mut out_peak = [0.0f32; MAX_CHANNELS];
        let mut frame = None;
        for mut samples in buffer.iter_samples() {
            let settings = params.next_sample_settings();
            let channels = samples.len().min(MAX_CHANNELS);
            for c in 0..channels {
                input[c] = samples.get_mut(c).copied().unwrap_or(0.0);
                in_peak[c] = in_peak[c].max(input[c].abs());
            }
            frame = Some(engine.process(&settings, &input[..channels], &mut output[..channels]));
            for c in 0..channels {
                if let Some(sample) = samples.get_mut(c) {
                    *sample = output[c];
                }
                out_peak[c] = out_peak[c].max(output[c].abs());
            }
        }

        for c in 0..MAX_CHANNELS {
            store_max(&shared.input_peak[c], gain_to_db(in_peak[c]));
            store_max(&shared.output_peak[c], gain_to_db(out_peak[c]));
        }
        if let Some(frame) = frame {
            shared.position.store(frame.position.to_bits(), Ordering::Relaxed);
            for b in 0..2 {
                for c in 0..2 {
                    shared.gain[b][c].store(frame.gain[b][c], Ordering::Relaxed);
                }
            }
            shared.harmonic.store(frame.harmonic, Ordering::Relaxed);
        }
        ProcessStatus::Normal
    }
}

impl ClapPlugin for OpenTremolo {
    const CLAP_ID: &'static str = "com.hamelatoire.tremolo";
    const CLAP_DESCRIPTION: Option<&'static str> =
        Some("A stereo tremolo and auto-pan with tempo-synced LFO shapes and a harmonic mode");
    const CLAP_MANUAL_URL: Option<&'static str> = None;
    const CLAP_SUPPORT_URL: Option<&'static str> = None;
    const CLAP_FEATURES: &'static [ClapFeature] = &[
        ClapFeature::AudioEffect,
        ClapFeature::Tremolo,
        ClapFeature::Mono,
        ClapFeature::Stereo,
    ];
}

impl Vst3Plugin for OpenTremolo {
    const VST3_CLASS_ID: [u8; 16] = *b"HamelatoireTrem_";
    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] = &[Vst3SubCategory::Fx, Vst3SubCategory::Modulation];
}

nice_export_clap!(OpenTremolo);
nice_export_vst3!(OpenTremolo);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hz_text_round_trips() {
        assert_eq!(hz_to_string(800.0), "800 Hz");
        assert_eq!(hz_to_string(2500.0), "2.50 kHz");
        assert_eq!(string_to_hz("2k"), Some(2000.0));
        assert_eq!(string_to_hz("150 Hz"), Some(150.0));
    }

    #[test]
    fn every_division_param_maps_to_its_division() {
        for i in 0..DivisionParam::variants().len() {
            assert!(DivisionParam::from_index(i).division().beats() > 0.0);
        }
        assert_eq!(DivisionParam::EighthTriplet.division(), Division::EighthTriplet);
        assert_eq!(DivisionParam::QuarterDotted.division(), Division::QuarterDotted);
    }

    #[test]
    fn every_shape_param_maps_to_its_shape() {
        assert_eq!(ShapeParam::variants().len(), Shape::ALL.len());
        for (i, shape) in Shape::ALL.iter().enumerate() {
            assert_eq!(ShapeParam::from_index(i).shape(), *shape);
        }
    }

    #[test]
    fn defaults() {
        let params = TremoloParams::default();
        assert_eq!(params.lfo_rate(), Rate::Hz(4.0));
        let block = params.block_settings();
        assert_eq!(block.mode, Mode::Tremolo);
        assert_eq!(block.shape, Shape::Sine);
        assert!(!block.harmonic);
        let s = params.sample_settings();
        assert_eq!(s.offset, 0.0);
        assert_eq!(s.output_gain, 1.0);
    }

    #[test]
    fn unity_output_gain_is_exact() {
        // Depth 0 is only bit-transparent if 0 dB is exactly 1.
        assert_eq!(util::db_to_gain(0.0), 1.0);
    }

    /// Sets a parameter the way a host does.
    fn set_plain<P: Param>(param: &P, value: P::Plain) {
        // SAFETY: the parameter outlives the call, and nothing else reads it meanwhile.
        unsafe { param.as_ptr()._internal_set_normalized_value(param.preview_normalized(value)) };
    }

    #[test]
    fn simple_view_flags_hidden_controls_that_shape_the_sound() {
        let params = TremoloParams::default();
        assert!(params.hidden_changes().is_empty());
        // Smoothing only matters for the shapes with jumps in them.
        set_plain(&params.smooth, 0.6);
        assert!(params.hidden_changes().is_empty());
        set_plain(&params.shape, ShapeParam::Square);
        assert_eq!(params.hidden_changes(), ["Smooth"]);
        // Stereo phase does nothing in the auto-pan.
        set_plain(&params.stereo_phase, 90.0);
        assert_eq!(params.hidden_changes(), ["Smooth", "Stereo phase"]);
        set_plain(&params.mode, ModeParam::Pan);
        assert_eq!(params.hidden_changes(), ["Smooth"]);
        set_plain(&params.mode, ModeParam::Tremolo);
        // The crossover only matters in the harmonic mode.
        set_plain(&params.crossover, 2000.0);
        assert_eq!(params.hidden_changes().len(), 2);
        set_plain(&params.harmonic, true);
        assert_eq!(params.hidden_changes(), ["Smooth", "Stereo phase", "Harmonic", "Crossover"]);
        // Controls the simple view shows don't count.
        set_plain(&params.depth, 0.1);
        set_plain(&params.rate, 2.0);
        assert_eq!(params.hidden_changes().len(), 4);
    }

    #[test]
    fn the_view_is_saved_with_the_session() {
        let params = TremoloParams::default();
        params.advanced_view.store(true, Ordering::Relaxed);
        let saved = params.serialize_fields();
        let loaded = TremoloParams::default();
        assert!(!loaded.advanced_view.load(Ordering::Relaxed));
        loaded.deserialize_fields(&saved);
        assert!(loaded.advanced_view.load(Ordering::Relaxed));
    }
}
