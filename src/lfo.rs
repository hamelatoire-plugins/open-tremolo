//! The LFO: its shapes, its rate in Hz or locked to the host's tempo, and the position it runs
//! at (ADR 0004). The rates and the song-position lock are adapted from Open Chorus.
//!
//! The LFO's position counts cycles: its whole part is the cycle number, which picks the random
//! shape's values, and its fractional part is the phase, 0 to 1 over one cycle. Each shape is
//! -1 to 1.

use std::f64::consts::{PI, TAU};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Sine,
    Triangle,
    Square,
    SawUp,
    SawDown,
    Random,
}

impl Shape {
    pub const ALL: [Shape; 6] = [Shape::Sine, Shape::Triangle, Shape::Square, Shape::SawUp, Shape::SawDown, Shape::Random];

    /// Whether the smoothing control changes this shape: only the shapes with jumps in them.
    pub fn uses_smoothing(self) -> bool {
        matches!(self, Shape::Square | Shape::SawUp | Shape::SawDown | Shape::Random)
    }
}

/// The random shape's value for a cycle, -1 to 1: a hash of the cycle number, so the same cycle
/// always has the same value, the right channel can reuse the left's values a few cycles later,
/// and a synced LFO plays the same sequence at the same place in the song.
pub fn random_value(cycle: i64) -> f32 {
    // SplitMix64's finaliser.
    let mut z = (cycle as u64).wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    ((z >> 40) as f64 / (1u64 << 24) as f64 * 2.0 - 1.0) as f32
}

/// A half-cosine step from 0 to 1 as `x` goes from 0 to 1.
fn ease(x: f64) -> f64 {
    0.5 - 0.5 * (PI * x.clamp(0.0, 1.0)).cos()
}

/// The shape's value at a position (in cycles). `smooth` (0 to 1) rounds off the jumps of the
/// square, the saws and the random steps: at 0 they jump (the engine's short gain slew still
/// keeps them from clicking), at 1 the square is a sine and the random shape glides all cycle.
pub fn shape_value(shape: Shape, position: f64, smooth: f32) -> f32 {
    let p = position.rem_euclid(1.0);
    // Each jump becomes a ramp `2 * h` of a cycle wide, centred on where the jump was.
    let h = smooth.clamp(0.0, 1.0) as f64 * 0.25;
    let value = match shape {
        Shape::Sine => (TAU * p).sin(),
        Shape::Triangle => {
            let t = (p + 0.25).rem_euclid(1.0);
            if t < 0.5 {
                4.0 * t - 1.0
            } else {
                3.0 - 4.0 * t
            }
        }
        Shape::Square => {
            // Up at 0, down at a half; x is the distance from the rising edge.
            let x = if p < 0.75 { p } else { p - 1.0 };
            let edge = |d: f64| {
                if d >= h {
                    1.0
                } else if d <= -h {
                    -1.0
                } else {
                    (PI * 0.5 * d / h).sin()
                }
            };
            if x < 0.25 {
                edge(x)
            } else {
                edge(0.5 - x)
            }
        }
        Shape::SawUp | Shape::SawDown => {
            // Rises from the middle, drops from the top to the bottom at a half.
            let ramp = |q: f64| if q < 0.5 { 2.0 * q } else { 2.0 * q - 2.0 };
            let up = if h > 0.0 && (p - 0.5).abs() < h {
                let (a, b) = (ramp(0.5 - h), ramp(0.5 + h));
                a + (b - a) * ease((p - (0.5 - h)) / (2.0 * h))
            } else {
                ramp(p)
            };
            if shape == Shape::SawDown {
                -up
            } else {
                up
            }
        }
        Shape::Random => {
            // Steps to the cycle's value at its start, gliding over `smooth` of the cycle.
            let cycle = position.floor() as i64;
            let (from, to) = (random_value(cycle - 1) as f64, random_value(cycle) as f64);
            let glide = smooth.clamp(0.0, 1.0) as f64;
            if glide > 0.0 && p < glide {
                from + (to - from) * ease(p / glide)
            } else {
                to
            }
        }
    };
    value as f32
}

/// A note length the LFO cycle can be locked to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Division {
    Bars8,
    Bars4,
    Bars2,
    Bar1,
    HalfDotted,
    Half,
    HalfTriplet,
    QuarterDotted,
    Quarter,
    QuarterTriplet,
    EighthDotted,
    Eighth,
    EighthTriplet,
    SixteenthDotted,
    Sixteenth,
    SixteenthTriplet,
    ThirtySecondDotted,
    ThirtySecond,
    ThirtySecondTriplet,
}

impl Division {
    /// The cycle's length in beats (quarter notes). A bar is four beats, a bar of 4/4.
    pub fn beats(self) -> f64 {
        use Division::*;
        let (note, factor) = match self {
            Bars8 => (32.0, 1.0),
            Bars4 => (16.0, 1.0),
            Bars2 => (8.0, 1.0),
            Bar1 => (4.0, 1.0),
            HalfDotted => (2.0, 1.5),
            Half => (2.0, 1.0),
            HalfTriplet => (2.0, 2.0 / 3.0),
            QuarterDotted => (1.0, 1.5),
            Quarter => (1.0, 1.0),
            QuarterTriplet => (1.0, 2.0 / 3.0),
            EighthDotted => (0.5, 1.5),
            Eighth => (0.5, 1.0),
            EighthTriplet => (0.5, 2.0 / 3.0),
            SixteenthDotted => (0.25, 1.5),
            Sixteenth => (0.25, 1.0),
            SixteenthTriplet => (0.25, 2.0 / 3.0),
            ThirtySecondDotted => (0.125, 1.5),
            ThirtySecond => (0.125, 1.0),
            ThirtySecondTriplet => (0.125, 2.0 / 3.0),
        };
        note * factor
    }

    /// The LFO's rate in Hz at a tempo in beats per minute.
    pub fn hz(self, tempo: f64) -> f64 {
        tempo / 60.0 / self.beats()
    }
}

/// The tempo to use when the host doesn't give one.
pub const DEFAULT_TEMPO: f64 = 120.0;

/// How fast the LFO runs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rate {
    Hz(f32),
    Sync(Division),
}

/// What the host's transport says at the start of a block.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Transport {
    pub playing: bool,
    pub tempo: Option<f64>,
    pub pos_beats: Option<f64>,
}

impl Transport {
    pub fn tempo(&self) -> f64 {
        self.tempo.filter(|t| t.is_finite() && *t > 0.0).unwrap_or(DEFAULT_TEMPO)
    }
}

/// A free-running LFO wraps its cycle count here, long before an f64 loses precision. The
/// random sequence repeats after this many cycles: days, even at the fastest rate.
const WRAP_CYCLES: f64 = (1u64 << 24) as f64;

/// The LFO's running position, shared by both channels; the right channel adds its offset.
#[derive(Clone, Debug, Default)]
pub struct Lfo {
    /// In cycles.
    position: f64,
    /// The step per sample, set at the start of each block.
    step: f64,
}

impl Lfo {
    /// Sets the rate for the block and, when the rate is synced and the host is playing with a
    /// known position, locks the LFO to the song position, so it lands on the same part of its
    /// cycle (and the same random values) at the same place in the song on every playback.
    pub fn begin_block(&mut self, rate: Rate, transport: &Transport, sample_rate: f32) {
        let hz = match rate {
            Rate::Hz(hz) => hz as f64,
            Rate::Sync(division) => division.hz(transport.tempo()),
        };
        self.step = if hz.is_finite() { hz.max(0.0) / sample_rate as f64 } else { 0.0 };
        if let (Rate::Sync(division), true, Some(pos)) = (rate, transport.playing, transport.pos_beats) {
            if pos.is_finite() {
                self.position = pos / division.beats();
            }
        }
    }

    /// The position for this sample, then advances by one sample.
    #[inline]
    pub fn advance(&mut self) -> f64 {
        let position = self.position;
        self.position += self.step;
        if self.position >= WRAP_CYCLES {
            self.position -= WRAP_CYCLES;
        }
        position
    }

    pub fn position(&self) -> f64 {
        self.position
    }

    /// Back to the start of a cycle, keeping the rate.
    pub fn reset(&mut self) {
        self.position = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn synced_rates() {
        assert!(close(Division::Quarter.hz(120.0), 2.0));
        assert!(close(Division::Bar1.hz(120.0), 0.5));
        assert!(close(Division::Bars8.hz(120.0), 0.0625));
        assert!(close(Division::Sixteenth.hz(90.0), 6.0));
        // Dotted notes are 1.5 times as long, triplets two thirds.
        assert!(close(Division::QuarterDotted.hz(120.0), 2.0 / 1.5));
        assert!(close(Division::EighthTriplet.hz(120.0), 6.0));
        assert!(close(Division::HalfDotted.beats(), 3.0));
    }

    #[test]
    fn each_note_is_dotted_then_straight_then_triplet() {
        use Division::*;
        let groups = [
            [HalfDotted, Half, HalfTriplet],
            [QuarterDotted, Quarter, QuarterTriplet],
            [EighthDotted, Eighth, EighthTriplet],
            [SixteenthDotted, Sixteenth, SixteenthTriplet],
            [ThirtySecondDotted, ThirtySecond, ThirtySecondTriplet],
        ];
        for group in groups {
            assert!(close(group[0].beats(), group[1].beats() * 1.5));
            assert!(close(group[2].beats(), group[1].beats() * 2.0 / 3.0));
        }
    }

    #[test]
    fn every_shape_stays_in_range() {
        for shape in Shape::ALL {
            for smooth in [0.0, 0.01, 0.3, 1.0] {
                for i in 0..4000 {
                    let x = shape_value(shape, i as f64 / 1000.0, smooth);
                    assert!((-1.0..=1.0).contains(&x), "{shape:?} {smooth} {x}");
                }
            }
        }
    }

    #[test]
    fn shapes_have_their_landmarks() {
        let v = |s, p| shape_value(s, p, 0.0);
        assert!(v(Shape::Sine, 0.0).abs() < 1e-6);
        assert!((v(Shape::Sine, 0.25) - 1.0).abs() < 1e-6);
        assert!((v(Shape::Triangle, 0.25) - 1.0).abs() < 1e-6);
        assert!((v(Shape::Triangle, 0.75) + 1.0).abs() < 1e-6);
        assert_eq!(v(Shape::Square, 0.1), 1.0);
        assert_eq!(v(Shape::Square, 0.6), -1.0);
        assert!((v(Shape::SawUp, 0.25) - 0.5).abs() < 1e-6);
        assert!((v(Shape::SawUp, 0.75) + 0.5).abs() < 1e-6);
        assert!((v(Shape::SawDown, 0.25) + 0.5).abs() < 1e-6);
        // The random shape holds one value per cycle.
        assert_eq!(v(Shape::Random, 3.1), v(Shape::Random, 3.9));
        assert_eq!(v(Shape::Random, 3.5), random_value(3));
    }

    #[test]
    fn a_fully_smoothed_square_is_a_sine() {
        for i in 0..1000 {
            let p = i as f64 / 1000.0;
            assert!((shape_value(Shape::Square, p, 1.0) - shape_value(Shape::Sine, p, 0.0)).abs() < 1e-5, "{p}");
        }
    }

    #[test]
    fn smoothing_removes_the_jumps() {
        // The biggest step between 1000 points per cycle: a jump is about 2, a smoothed edge small.
        let biggest_step = |shape, smooth| {
            (0..3000).fold(0.0f32, |m, i| {
                let a = shape_value(shape, i as f64 / 1000.0, smooth);
                let b = shape_value(shape, (i + 1) as f64 / 1000.0, smooth);
                m.max((a - b).abs())
            })
        };
        for shape in [Shape::Square, Shape::SawUp, Shape::SawDown] {
            assert!(biggest_step(shape, 0.0) > 1.5, "{shape:?}");
            assert!(biggest_step(shape, 0.2) < 0.1, "{shape:?}");
        }
        assert!(biggest_step(Shape::Random, 0.2) < 0.1);
    }

    #[test]
    fn random_values_vary_and_repeat() {
        let values: Vec<f32> = (0..1000).map(random_value).collect();
        assert!(values.iter().all(|v| (-1.0..=1.0).contains(v)));
        let mean = values.iter().sum::<f32>() / 1000.0;
        assert!(mean.abs() < 0.1, "{mean}");
        assert!(values.windows(2).filter(|w| w[0] != w[1]).count() > 990);
        assert_eq!(random_value(42), random_value(42));
    }

    #[test]
    fn free_rate_advances_the_position() {
        let mut lfo = Lfo::default();
        lfo.begin_block(Rate::Hz(2.0), &Transport::default(), 48_000.0);
        for _ in 0..30_000 {
            lfo.advance();
        }
        assert!(close(lfo.position(), 1.25));
    }

    #[test]
    fn synced_position_follows_the_song() {
        let mut lfo = Lfo::default();
        let transport = Transport { playing: true, tempo: Some(120.0), pos_beats: Some(5.5) };
        // A bar-long cycle at beat 5.5 is three eighths through its second cycle.
        lfo.begin_block(Rate::Sync(Division::Bar1), &transport, 48_000.0);
        assert!(close(lfo.position(), 1.375));
        // One beat later (half a second at 120 BPM) it has moved a quarter.
        for _ in 0..24_000 {
            lfo.advance();
        }
        assert!((lfo.position() - 1.625).abs() < 1e-6);
        // Stopped, it keeps running at the tempo's rate.
        let stopped = Transport { playing: false, ..transport };
        lfo.begin_block(Rate::Sync(Division::Bar1), &stopped, 48_000.0);
        assert!((lfo.position() - 1.625).abs() < 1e-6);
    }

    #[test]
    fn missing_tempo_falls_back_to_120() {
        assert_eq!(Transport::default().tempo(), DEFAULT_TEMPO);
        assert_eq!(Transport { tempo: Some(0.0), ..Default::default() }.tempo(), DEFAULT_TEMPO);
        assert_eq!(Transport { tempo: Some(f64::NAN), ..Default::default() }.tempo(), DEFAULT_TEMPO);
    }
}
