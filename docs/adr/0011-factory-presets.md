---
status: accepted (built)
---

# Factory presets are applied by the editor through the host

The editor has a preset menu with twelve factory presets: Gentle Sway, Valve Throb, Harmonic Shimmer, Stereo Bounce, Eighth Chop, Sixteenth Stutter, Dotted Gate, Quarter Pump, Triplet Swing, Random Flicker, Slow Drift Pan and Ping-Pong Pan. They cover free-running and tempo-synced tremolo, the harmonic mode and the auto-pan. A preset is a list of parameter IDs and plain values in `src/presets.rs`; any parameter it leaves out goes back to its default, so applying a preset always gives the same sound. Output is left where it is, so a preset can be auditioned at the user's level. The mode is part of a preset, since the auto-pan presets only make sense panning.

Applying a preset sets each parameter through the host like a knob move, so it's undoable and recorded by automation. There's no preset parameter and nothing extra saved with the session: the menu shows a preset's name for as long as every parameter matches it, and "Custom" once something moves.

This follows the other plugins in the family (open-lofi's ADR on factory presets).

## Considered Options

- **A preset parameter the host can automate:** switching it would have to set every other parameter from the audio thread, which hosts don't expect, and its saved value could disagree with the knobs.
- **The host's own preset system:** it differs per format and host, and CLAP presets need a preset-discovery factory nice-plug doesn't provide.

## Consequences

- Adding a preset is a new entry in `PRESETS`. Tests check that every value names a real parameter and fits its range, that applying a preset sets the parameters and keeps Output, and that an applied preset is recognised until a knob moves.
- Choices are stored by index, so the enum variants' order in `src/lib.rs` is part of the presets. Add new shapes or note lengths without reordering the old ones (they're also saved by sessions).
- The presets only use generic names. Don't name them after products or brands.
- The same menu also lists the user's own presets, saved as files (ADR 0014). They sit below the factory presets and don't change how these are applied.
