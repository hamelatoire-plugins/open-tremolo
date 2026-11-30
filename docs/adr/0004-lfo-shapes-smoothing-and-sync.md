---
status: accepted (built)
---

# LFO shapes, smoothing, and a position that counts cycles

`src/lfo.rs` has six shapes: sine, triangle, square, saw up, saw down and random. Its rates, note lengths (straight, dotted and triplet, from 8 bars to 1/32) and song-position lock come from Open Chorus and Open Auto Filter: when the rate is synced and the host is playing, each block sets the LFO from the host's position in beats, so the tremolo pulses the same way at the same place in the song on every playback.

The LFO's position counts cycles instead of wrapping at 1. Its fractional part is the phase; its whole part is the cycle number, which the random shape hashes to get that cycle's value (`random_value`). That makes the random shape:

- **repeatable:** synced, the same bar of the song gets the same random levels on every playback;
- **stateless:** the editor draws the same values the audio thread plays, from the position alone;
- **consistent in stereo:** the right channel, running ahead by the stereo phase, reaches the same values a little earlier, and at 0° both channels are identical.

One **Smooth** control rounds off the jumps in the shapes that have them. The square's edges and the saws' drops become half-cosine ramps up to half a cycle wide, centred on where the jump was; at 100% the square is exactly a sine (`a_fully_smoothed_square_is_a_sine`). The random shape glides from the last cycle's value to the new one over that fraction of the cycle. Sine and triangle have no jumps, so the editor dims the knob for them.

## Considered Options

- **A random generator stepped on each cycle:** simpler, but every playback would differ, and a jump in the song position would need special handling.
- **A smoothing time in ms instead of a fraction of the cycle:** the same setting would sound different at every rate. The engine's short gain slew ([ADR 0006](0006-click-free-with-no-latency.md)) already keeps a 0% edge from clicking.

## Consequences

- A free-running LFO wraps its cycle count at 2^24 cycles to keep the position precise, so its random sequence repeats after that: days, even at 30 Hz.
- Without a host tempo (the standalone), a synced LFO runs at 120 BPM.
