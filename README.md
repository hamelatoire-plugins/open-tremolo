# Open Tremolo

A stereo tremolo and auto-pan in VST3 and CLAP formats (plus Audio Unit on macOS), written in
Rust with [nice-plug](https://codeberg.org/RustAudio/nice-plug) and egui: an LFO that moves the
level up and down or the sound from side to side, free or locked to your song's tempo, with a
harmonic mode that moves the lows and the highs in opposite directions.

<img src="docs/screenshots/plugin.png" alt="Open Tremolo in its advanced view with the harmonic mode on: one cycle of a sine LFO drawn as the gain of the low band in orange and the high band in blue, with dots for the left channel and rings for the right, live gain bars for each channel and band, input and output meters, and the LFO, modulation and output controls" width="760">

The simple view, with the harmonic mode on in the advanced view and the simple one warning about it:

<img src="docs/screenshots/simple.png" alt="Open Tremolo in its simple view: the same LFO graph and meters, with the shape, rate and depth controls, and an orange line under the depth knob saying Also set in Advanced: Harmonic" width="760">

- **Simple and advanced views**: SIMPLE (the default) shows the mode, the shapes, the rate with
  its Hz or SYNC switch, the depth and the output. ADVANCED adds the harmonic mode, smoothing,
  stereo phase and the crossover. The view only changes what's drawn: hidden controls keep their
  values and keep shaping the sound. When one of them is set away from its default, the simple
  view says so in orange ("Also set in Advanced: …"), and clicking that opens the advanced view.
- **Two modes**: **Tremolo** (the level goes up and down) and **Auto-pan** (the sound moves
  between the left and the right; on a mono track it works as a tremolo).
- **Six shapes**: sine, triangle, square, saw up, saw down and random (a new level every cycle).
- **Smooth** (advanced) rounds off the jumps of the square, the saws and the random steps: at 100% the
  square becomes a sine and the random shape glides all cycle.
- **Rate** from 0.05 to 30 Hz, or **synced** to the host's tempo from 8 bars to 1/32
  (straight, dotted or triplet). Synced, the LFO follows the song position, so it pulses the
  same way, random levels included, on every playback.
- **Depth**: how far the level (or the pan) moves. At 0% the sound passes through bit for bit.
- **Stereo phase** (advanced): how far ahead the right channel's LFO runs of the left's, up to 180°, where
  the tremolo bounces from side to side.
- **Harmonic** mode (advanced): splits the sound at the **Crossover** (150 Hz to 5 kHz) and moves the lows
  and the highs in opposite directions, for a tremolo that sweeps the tone as much as the level.
- **Output** gain.
- **Factory presets**: Gentle Sway, Valve Throb, Harmonic Shimmer, Stereo Bounce, Eighth Chop,
  Sixteenth Stutter, Dotted Gate, Quarter Pump, Triplet Swing, Random Flicker, Slow Drift Pan
  and Ping-Pong Pan, free-running and tempo-synced. They set everything but the output, and the
  menu shows a preset's name until a knob moves.
- **User presets**: save the current settings under a name, load them from the same menu, and delete
  them. Each one is a JSON file in `Documents\Hamelatoire\Open Tremolo\Presets` (on macOS,
  `~/Library/Audio/Presets/Hamelatoire/Open Tremolo/Presets`); the menu's Folder button opens it. Output
  is left alone when loading, as for the factory presets. See [ADR 0014](docs/adr/0014-user-presets.md).
- The **LFO's shape** drawn as what it does to the sound (the gain, or the pan position) with
  where each channel is in it, the **gain** of each channel and band right now, and **input and
  output meters**.
- Mono or stereo, click-free, with no latency. Drag the corner to resize the window. Drag a
  knob up or down to turn it, hold Shift for fine steps, and double-click to reset it.

## How it works

The LFO in [`src/lfo.rs`](src/lfo.rs) counts cycles: the fraction is the phase, and the whole
number picks the random shape's value, so the random levels repeat with the song and the editor
draws exactly what plays. [`src/tremolo.rs`](src/tremolo.rs) turns the LFO's value into a gain
for each channel (the tremolo never goes above unity, and the auto-pan keeps the side the sound
moves towards at unity), slews every gain over 1.5 ms so even a hard square doesn't click, and
in the harmonic mode splits each channel with a fourth-order Linkwitz-Riley crossover whose
bands add back up flat. Nothing is delayed and nothing is allocated on the audio thread.

Decisions behind the design, and the alternatives that were turned down, are recorded in
[`docs/adr/`](docs/adr). Check there before changing how something works. An ADR marked
`proposed` isn't built on `main` yet.

## Building

```sh
cargo xtask bundle tremolo --release
```

This writes `target/bundled/OpenTremolo.vst3` and `OpenTremolo.clap`. On Windows, copy them to
`C:\Program Files\Common Files\VST3` and `C:\Program Files\Common Files\CLAP`, or use the
installer below.

Every push to `main` and every pull request is built for Windows, Linux and macOS (universal:
Apple Silicon and Intel) by `.github/workflows/build.yml`. The bundles are attached to each run
as artifacts. A pull request that only changes the website or documentation (`site/`, `docs/`,
`.claude/`, `.github/workflows/pages.yml` or any `.md` file) skips the build steps, so its
required checks pass at once.

The macOS build also has `OpenTremolo.component`, an Audio Unit for Logic, GarageBand and other
hosts that only load Audio Units. It's the CLAP wrapped with
[clap-wrapper](https://github.com/free-audio/clap-wrapper), with the CLAP inside it, so it works
on its own. To build it on a Mac, run `./au/build.sh` after
`cargo xtask bundle-universal tremolo --release`. CI checks it with Apple's `auval`.

The macOS builds aren't signed, so macOS blocks them at first. After copying them to
`~/Library/Audio/Plug-Ins/VST3`, `~/Library/Audio/Plug-Ins/CLAP` and
`~/Library/Audio/Plug-Ins/Components`, clear the quarantine flag with
`xattr -dr com.apple.quarantine` on each bundle.

There's also a standalone app:

```sh
cargo run --release --bin tremolo-standalone -- --input-device ""
```

An empty `--input-device` lists the available inputs. Pass one of the names to process it. If
WASAPI complains about the buffer size, pass `--sample-rate` and `--period-size` to match the
interface, such as `--sample-rate 44100 --period-size 1024`. The standalone has no transport,
so a synced LFO runs at 120 BPM.

### Installing on Windows with the wizard

Download `open-tremolo-<version>-windows-setup.exe` from the
[latest release](https://github.com/hamelatoire-plugins/open-tremolo/releases/latest) and run
it. It asks for administrator rights, then has a checkbox for each format: VST3 goes to
`C:\Program Files\Common Files\VST3` and CLAP to `C:\Program Files\Common Files\CLAP`. Run it
again to update. The installer isn't signed, so SmartScreen may warn about it. Choose
"More info", then "Run anyway".

To build the installer yourself, install [Inno Setup](https://jrsoftware.org/isinfo.php) 6,
bundle the plugin, then run `installer/windows/build.ps1`:

```powershell
cargo xtask bundle tremolo --release
./installer/windows/build.ps1
```

It writes the installer to `target/installer/`.

### Installing on macOS with the installer

Download `open-tremolo-<version>-macos.pkg` from the
[latest release](https://github.com/hamelatoire-plugins/open-tremolo/releases/latest) and open it.
Choose **Customize** to untick formats. The plugin (universal: Apple Silicon and Intel) goes to
`/Library/Audio/Plug-Ins/VST3`, `.../CLAP` and `.../Components` (the Audio Unit),
so the installer asks for an administrator password. Open a newer one to update.

The package isn't signed or notarized yet, so macOS refuses to open it at first:

- **macOS 15 Sequoia and later:** click **Done**, open **System Settings → Privacy & Security**,
  scroll down to the message about the package and click **Open Anyway**, then confirm with your
  password.
- **macOS 14 and earlier:** Control-click (or right-click) the package in Finder, choose
  **Open**, then **Open** again in the dialog.

Plugins installed by the package aren't quarantined, so they load without the `xattr` step the
zip needs. If you copied the plugin to `~/Library/Audio/Plug-Ins` before, delete that copy so
your host doesn't list it twice. macOS has no uninstaller for packages: to remove the plugin,
delete its bundles from the folders above, then forget its receipts:

```sh
pkgutil --pkgs | grep com.hamelatoire.open-tremolo
sudo pkgutil --forget com.hamelatoire.open-tremolo.vst3   # and .clap, .au
```

To build the package yourself on a Mac, bundle the plugin and the Audio Unit as above, then run
`./installer/macos/build.sh`. It writes the package to `target/installer/`. See
[ADR 0012](docs/adr/0012-macos-installer-with-pkgbuild.md).

### Installing on Linux with a package

Each release has a package for each distribution family, from the
[latest release](https://github.com/hamelatoire-plugins/open-tremolo/releases/latest):

- Debian and Ubuntu: `open-tremolo-<version>-linux-amd64.deb`, with `sudo apt install ./<file>`
- Fedora: `open-tremolo-<version>-linux-x86_64.rpm`, with `sudo dnf install ./<file>`
- Arch: `open-tremolo-<version>-linux-x86_64.pkg.tar.zst`, with `sudo pacman -U ./<file>`

The plugins go to `/usr/lib/vst3/OpenTremolo.vst3` and `/usr/lib/clap/OpenTremolo.clap`, where hosts
look by default. Installing needs root. Remove the plugin with the same package manager:
`sudo apt remove open-tremolo`, `sudo dnf remove open-tremolo` or `sudo pacman -R open-tremolo`.

Without root, copy the bundles into `~/.vst3` and `~/.clap` from the zip instead. Then your host
may list the plugin twice if the package is installed too.

To build the packages yourself, bundle the plugin, then run `./installer/linux/build.sh`. It
builds whichever of `dpkg-deb`, `rpmbuild` and `makepkg` is installed, and writes to
`target/installer/`. Run `makepkg` as a normal user. See
[ADR 0015](docs/adr/0015-linux-packages.md).

## Tests

```sh
cargo test --lib
```

The tests check that depth 0 passes the input through bit for bit in both modes and with every
shape, that a full-depth tremolo swings from silence to unity and never above, that stereo
phase moves the right channel (and that at 0° random is identical on both sides), the
auto-pan's hard left, centre and hard right, that the auto-pan works as a tremolo in mono, that
the crossover's bands add back up flat from 50 Hz to 12 kHz, that the harmonic mode moves the
lows and the highs in opposite directions, that switching the harmonic mode, a hard square edge
and a change of mode don't click, the shapes' landmarks and range, that a fully smoothed square
is a sine and smoothing removes every jump, the random values, the synced rates (dotted and
triplet) and the position locked to the song, that nothing produces NaNs or denormals from NaN
and infinite input, that there's no latency, that every preset names real parameters in range,
sets them and is recognised once applied, that user presets save, load and delete as JSON files and skip bad ones, that the simple view names the advanced controls that are changed, that the view is saved with the session, and that processing never allocates.

## Releases

To publish a [release](https://github.com/hamelatoire-plugins/open-tremolo/releases), add a
label to the pull request before merging it:

| Label           | Example         |
| --------------- | --------------- |
| `release:patch` | 0.1.4 → 0.1.5   |
| `release:minor` | 0.1.4 → 0.2.0   |
| `release:major` | 0.1.4 → 1.0.0   |

A merge without one of these labels publishes nothing. The release has the VST3 and CLAP
bundles for Windows, Linux and macOS attached, the Audio Unit in the macOS zip, the Windows and macOS
installers, and the Linux packages (.deb, .rpm and Arch). To publish a specific version, push a tag such as `v0.2.0`. See
[ADR 0008](docs/adr/0008-release-label-on-the-pull-request.md).

After a release, run `/update-website` in Claude Code. The skill in
`.claude/skills/update-website/` compares the site in `site/` with what the release contains,
then opens a pull request for whatever is out of date.

## Licence

GPL-3.0-or-later; see `COPYING`.
