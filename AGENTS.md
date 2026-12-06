# Open Tremolo

A stereo tremolo and auto-pan plugin (VST3 and CLAP, plus an Audio Unit on macOS) in Rust, built with nice-plug and egui: an LFO with six shapes, free or tempo-synced, moving the level or the pan position, with stereo phase and a harmonic (band-split) mode. `README.md` covers the features, how to build it and the release process. `docs/adr/` records why things are the way they are: read the ADR before changing what it covers. An ADR marked `proposed` isn't built on `main`.

## Commands

```sh
cargo test --lib                              # LFO, gain laws, crossover and engine tests
cargo xtask bundle tremolo --release          # target/bundled/OpenTremolo.vst3 and .clap
cargo run --release --bin tremolo-standalone -- --input-device ""
```

Check changes to the editor in a host or the standalone, since the tests only cover the processing. Listen to changes to the shapes, the gain laws or the harmonic mode on real material too (guitar, keys, drums, pads): the tests check levels, timing and stability, not how it sounds.

## Where things are

- `src/lfo.rs`: the shapes and Smooth, the random values hashed from the cycle number, the synced note lengths, and the position locked to the song (ADR 0004).
- `src/tremolo.rs`: the engine: the tremolo and pan laws (ADR 0003), the Linkwitz-Riley crossover for the harmonic mode (ADR 0005), and the gain slew and harmonic crossfade (ADR 0006).
- `src/presets.rs`: the factory presets, applied by the editor through the host (ADR 0011). Choices are stored by index, so don't reorder enum variants.
- `src/user_presets.rs`: the user presets as JSON files, copied unchanged from open-lofi (ADR 0014). Don't edit it here; a fix goes to open-lofi and is copied across.
- `src/lib.rs`: parameters, the host transport and what the editor reads. `src/editor.rs`: the window, with its simple and advanced views (ADR 0013). A new control goes in one view or the other; an advanced-only one that changes the sound also goes in `TremoloParams::hidden_changes`.
- `installer/`: the Windows wizard (`windows/`, ADR 0009), the macOS package (`macos/`, ADR 0012) and the Linux packages (`linux/build.sh`: .deb, .rpm and Arch, system-wide, ADR 0015).

## Rules the code depends on

- **Real-time safe `process`:** allocate nothing in `process` and never lock on the audio thread. `assert_process_allocs` fails debug builds that allocate in `process`, and `processing_never_allocates` makes the same check in the tests; keep it passing.
- **Depth 0 is bit-transparent and there's no latency:** with the harmonic mode off, every gain lands exactly on 1 (`depth_zero_is_bit_transparent`, ADR 0003), and nothing looks ahead (`no_latency`, ADR 0006).
- **Click-free:** every gain goes through the 1.5 ms slew and the harmonic mode crossfades (`hard_edges_and_mode_changes_do_not_click`, `switching_harmonic_mode_crossfades`). Don't bypass them for a new shape or mode.
- **No gain above unity:** the tremolo and the pan only turn the sound down; only Output boosts.
- **No NaNs or denormals out:** non-finite input is treated as silence and the filter states are flushed (`no_nans_or_denormals`).
- **Saved identities are permanent:** hosts save the parameter `#[id]`s, the enum variant `#[id]`s, the `advanced_view` and `user-preset` persist keys (ADR 0013, ADR 0014), `CLAP_ID`, `VST3_CLASS_ID`, the AU's manufacturer and subtype codes in `au/CMakeLists.txt` (ADR 0010), the installer's `AppId` (ADR 0009), the macOS package identifiers (ADR 0012) and the Linux package names (ADR 0015). Renaming one breaks every saved session or install, so add new ones beside the old ones.
- **GPL-3.0-or-later:** the project's licence (ADR 0002). A new dependency needs a GPL-compatible licence.

## Pull requests

- `main` only accepts pull requests, and a ruleset requires the checks `Build windows`, `Build linux` and `Build macos-universal` by name. Renaming the build job in `.github/workflows/build.yml` means updating the ruleset. Auto-merge is on, so a pull request can be set to merge once those checks pass.
- A merged pull request publishes a release only when it has a `release:patch`, `release:minor` or `release:major` label (ADR 0008). Leave the label to the user unless they name one.
- Commit with the GitHub noreply address. The repository is public, so personal email addresses, local paths and credentials stay out of commits.
- Stage files by exact path.
- Show visible changes with screenshots in the pull request description. For changes with nothing visible, say so instead.
- After a release, `/update-website` brings `site/` up to date with it.
