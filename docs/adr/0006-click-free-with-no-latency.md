---
status: accepted (built)
---

# Click-free, with no latency

A tremolo is often used on drums and on whole mixes, where any latency or click shows. So the plugin reports no latency and nothing in it looks ahead: the dry path is a gain, and the harmonic mode adds only minimum-phase filters ([ADR 0005](0005-harmonic-tremolo-with-a-linkwitz-riley-crossover.md)).

Clicks are kept out in three layers:

- **Parameters** are smoothed by nice-plug: depth, smooth and output over 30 ms, stereo phase over 50 ms, the crossover logarithmically over 30 ms.
- **Every gain** follows its target through a one-pole slew of 1.5 ms (`GAIN_SLEW_MS`). A square at 0% smooth still takes about a millisecond to switch, which sounds like a hard chop but not a click; switching the shape or the mode mid-cycle glides the same way (`hard_edges_and_mode_changes_do_not_click`). The slew snaps its last step, so a gain lands exactly on 1.
- **The harmonic mode** crossfades between the plain and the split signal over 20 ms when it's switched (`switching_harmonic_mode_crossfades`).

## Considered Options

- **A longer slew:** even softer edges, but it would round off fast rates: a 30 Hz square has 17 ms half cycles.
- **Smoothing only through the Smooth control:** at 0% a square would jump in a single sample and click on anything with low end.

## Consequences

- At 0% smooth the square's edges are about a millisecond long, not instant. That's deliberate.
- `process` allocates nothing and takes no locks (`processing_never_allocates`, and `assert_process_allocs` in debug builds).
