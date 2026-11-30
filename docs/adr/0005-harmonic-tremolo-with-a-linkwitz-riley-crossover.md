---
status: accepted (built)
---

# The harmonic tremolo splits the sound with a Linkwitz-Riley crossover

The harmonic mode splits the sound at the Crossover frequency (150 Hz to 5 kHz) and moves the two bands in opposite directions: the lows follow the LFO and the highs its inverse, so the level stays fairly even while the tone sweeps between dark and bright. In the auto-pan the bands pan to opposite sides.

The split is a fourth-order Linkwitz-Riley crossover: for each band, two Butterworth state-variable filters in a row (`Crossover` in `src/tremolo.rs`). Its two bands add back up to the input's level at every frequency (`crossover_bands_add_back_up_to_a_flat_level`), so with the gains equal the only change is a gentle phase shift around the crossover. The state-variable filters are the trapezoidal kind, so the crossover can be moved while the sound plays without clicks.

## Considered Options

- **A second-order (12 dB per octave) split:** cheaper, but its bands only add up flat with one of them inverted, and they overlap so much the effect is weak.
- **A linear-phase (FIR) crossover:** no phase shift at all, but it adds latency, which the plugin avoids ([ADR 0006](0006-click-free-with-no-latency.md)).

## Consequences

- With the harmonic mode on, depth 0 is no longer bit-transparent: the sound goes through the crossover's all-pass phase shift.
- The crossover always runs, even with the harmonic mode off, so its filters are ready when it fades in.
