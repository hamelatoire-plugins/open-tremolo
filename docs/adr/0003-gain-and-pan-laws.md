---
status: accepted (built)
---

# The tremolo and the auto-pan only ever turn the sound down

Both modes turn the LFO's value (-1 to 1) into gains in `target_gains` in `src/tremolo.rs`.

- **Tremolo:** the gain is `1 - depth * (1 - value) / 2`. It is unity at the top of the LFO and `1 - depth` at the bottom, so the peaks of the sound pass through untouched and 100% depth goes down to silence. Stereo phase runs the right channel's LFO up to half a cycle ahead of the left's: at 180° the sound bounces from side to side.
- **Auto-pan:** the pan position is `depth * value`, -1 left to 1 right. The side the sound moves towards stays at unity and the other side falls along a quarter cosine, reaching silence at a hard pan. The centre is unity on both sides, so a stereo source keeps its image and 0% depth is transparent. Stereo phase doesn't apply, since there is one pan position. On a mono track there's nowhere to pan, so the auto-pan works as a tremolo.

## Considered Options

- **A tremolo centred on unity (the gain swinging above and below 1):** keeps the average level, but boosts the peaks and can clip at full depth.
- **An equal-power (constant-power) pan law:** keeps the loudness steady as the sound moves, but needs +3 dB on the near side to keep the centre at unity, so it can clip. The law used here dips by 3 dB in total at a hard pan, which is what most balance controls do.
- **Summing to mono before panning:** a true pan of a mono source, but it throws away a stereo source's image.

## Consequences

- At depth 0 every gain is exactly 1 and the output is bit-for-bit the input (`depth_zero_is_bit_transparent`), unless the harmonic mode is on ([ADR 0005](0005-harmonic-tremolo-with-a-linkwitz-riley-crossover.md)).
- Nothing in the plugin can make the sound louder than the input except the Output knob.
