# Forma local release

## Local 0.1.0 packages

The engine and Studio share version 0.1.0. The packager reads both manifests and checks they match. Find the following archives under `engine/dist/forma-0.1.0/` after packaging with the Windows option. Desktop archives are unsigned local builds. The [website](https://draysh.github.io/Forma/) includes the source SDK.

| Archive | Use |
| --- | --- |
| `forma-0.1.0-sdk.zip` | Extract at a new root. Use the Cargo workspace in `engine/` and keep the adjacent LICENSE. Includes Rust source, lockfile, examples, tests, Qt adapter, fonts, artwork, notices and web build files. Generated previews, recordings and third-party crate sources are excluded. |
| `forma-0.1.0-site.zip` | Serve the extracted directory over HTTP. |
| `forma-0.1.0-linux-x86_64.zip` | Extract and run `./forma-studio --reel --liquid`. |
| `forma-0.1.0-windows-x86_64.zip` | Extract and run `.\forma-studio.exe --reel --liquid` in PowerShell. This local build uses MinGW. |

For a Rust consumer, keep the extracted source together and add a dependency such as `forma-engine = { path = "../forma-0.1.0/engine" }` under `[dependencies]`, adjusting the path to your copy. Start with `engine/examples/preferences.rs` or `engine/qt/test/`. Studio is optional.

Check `SHA256SUMS` with `sha256sum -c SHA256SUMS` inside the version directory. The checksums detect damaged or mismatched archives. They do not authenticate the publisher.

## Try the components

After running `./build-web.sh`, open `Forma Liquid.html` in a browser to run offline. The component catalog contains 100 interactive examples. Choose **Reference** below a section title to display method names and usage notes, then use a method button to copy its Rust example. **Examples** returns to the controls. **Browse** opens the index on narrow displays.

The desktop package contains the native executable for the named host. Extract it alongside the notices. On Linux, launch the catalog with the following command.

```sh
./forma-studio --library --liquid
```

Open the design system with `./forma-studio --system --liquid`, `?system&glass=liquid` or `Forma System.html`. Adjust density, text size, corners, glass clarity and playful details. Use **Theme** for color, material and response. **Copy Rust** exports both groups of choices. Bookmark the served URL to save the combination. Native and offline previews retain edits only for the session.

Open Reel with `./forma-studio --reel --liquid`, `?reel&glass=liquid` or `Forma Reel.html`. Press Space to start playback. Drag the filmstrip ends to trim or drag a waveform to shift its timing. The download button saves the mix as WAV. All clips are generated locally and edits last for the session. Web playback uses Web Audio. Desktop uses the default audio device through CPAL and needs the ALSA library on Linux.

Open Postcards with `./forma-studio --postcards --liquid`, `?postcards&glass=liquid` or `Forma Postcards.html`. Use the three dots to open or save a JSON preset. **Export** produces a PNG. Desktop uses a platform file dialog and web uses the browser’s file chooser and downloads. Save a preset before closing the app to keep your edits. On Linux the file dialog needs a working desktop portal.

Open Nightfall with `./forma-studio --nightfall --liquid`, `?nightfall&glass=liquid` or `Forma Nightfall.html`. Use **Save scene** to update the served URL with the layer settings. Native and offline saves are session-only. The optional Qt Quick host and its test bridge live in the source tree and add no Qt dependencies to this package.

Open Theme studio with `./forma-studio --theme --liquid`, `?theme&glass=liquid` or `Forma Theme.html`. **Mix color** opens the bottle and **Theme studio** brings your color back. **Copy Rust** exports accent colors, material, response and the selected light or dark mode. On the served site, bookmark the URL to keep these choices across reloads.

Open the accent mixer with `./forma-studio --accent --liquid`, `?accent&glass=liquid` or `Forma Accent.html`. Seed any view using `--ink=7ae7d2` on desktop or `&ink=7ae7d2` in a query. Six hex digits update the preview as you type. Press Enter to expand a three-digit value. **Copy hex** returns the original sRGB color, even when **UI tint** shows an adjusted value. Custom colors are recorded in the served URL. Standalone HTML and desktop edits last for the current session.

The command menu opens with `./forma-studio --commands --liquid`, `?library=12&glass=liquid&commands` or `Forma Commands.html`. Use Ctrl+K, ⌘K or the search icon to reopen it. The slash shortcut works outside a text field. Type a title or a Rust method, move with the arrow keys and press Enter. Press Esc to dismiss.

Open the schedule example with `./forma-studio --quiet-hours --liquid`, `?quiet&glass=liquid` or `Forma Quiet Hours.html`. Tap the sun or moon to shift a time by 12 hours. The weekday buttons select start days. **Copy JSON** exports the local schedule, with matching endpoints interpreted as 24 hours. Closing the example discards unsaved edits. System notification settings stay unchanged.

Start the focus timer with `./forma-studio --focus --liquid`, visit `?focus&glass=liquid` on the static site or open `Forma Focus.html` offline. Switch scenes while the timer runs. Changing duration resets it. There are no sounds or system notifications. Reloading the page or closing the app ends the session.

Other entry points include `--volume`, `--components`, `--keyboard`, `--materials` and `--controls`. Outside text fields, **G** enables or disables glass. **L** compares the two glass treatments. The default remains solid. **Tab** and **Shift+Tab** move between controls, arrow keys move the focused slider, and Space or Enter activates a focused button.

## Static site

Extract `forma-site.zip` at the site root or a repository subdirectory, retaining its directory layout. Serve it over HTTP. The default entry is the Forma homepage. The component catalog, examples and guide use `#/components`, `#/examples` and `#/guide`. The site includes a public source download matching the versioned SDK. Rebuild the website whenever SDK files change before creating the release archives. Legacy query links open the full studio. Append `?library=12&glass=liquid` for the Motion section, `?components&glass=liquid` for the preset editor or `?volume&glass=liquid` for the volume fixture. The included `embed.html` demonstrates focus passing between host controls and a same-origin embedded component. Its output follows the simulated level. No system volume changes occur.

## Build from the workspace

Use Rust with the wasm32-unknown-unknown target, Python 3.11 or newer and Node.js. The first run needs access to the locked crates. Run from `engine`.

```sh
cargo fetch --locked
cargo test --workspace --release --locked
cargo build --release --locked -p forma-studio
cargo doc --locked --no-deps -p forma-engine
python3 tools/notices.py --check
./build-web.sh
node web/check.mjs
python3 tools/package.py
python3 tools/package.py --verify --smoke-sdk
```

The default packages are SDK, site and host desktop. The existing `dist/forma-site.zip` and host alias remain available. On Linux with the MinGW x64 toolchain, add the Windows archive using the following commands after building the host and site.

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --locked --target x86_64-pc-windows-gnu -p forma-studio
python3 tools/package.py --windows
python3 tools/package.py --verify
```

The packager stages the selected artifacts, fixes ZIP entry timestamps and permissions, checks contents and writes a sorted checksum manifest. Rebuild binaries and the site first. An older optional platform archive moves to `dist/previous/` when omitted from a subsequent build. The manual GitHub workflow includes desktop tests and two window checks on Linux, macOS and Windows, Linux Qt, profiling, packaging and WebAssembly. It has no publication step.

The SDK includes `GETTING_STARTED.md` and the compact editor geometry example. Run `python3 tools/test_package.py` to exercise the packaging checks. The `--smoke-sdk` option builds a separate consumer against a fresh extraction using the local Cargo cache. The site archive must ship that same SDK byte for byte.

For the player-first example, use `--player --liquid`, `studio.html?cutroom&player&glass=liquid` or `Forma Player.html`. Existing `--cutroom` opens the two-dock workspace. To profile the 4,096-file list after building, use `cargo run --locked --release -p forma-studio --example workspace_profile -- --soak` and `node web/workspace-profile.mjs --soak`.

## Verified locally

- The release workspace tests passed on Linux x64 and on the Windows x64 GNU build under Wine. The ignored visual refresh only updates references on request. Reel presented a 1280 × 1440 window in both runs. The Windows MSVC release workspace also passed a cross-target type check.
- Qt 6.12.1 passed offscreen input and accessibility checks at three scale factors on Linux. See `qt/README.md`.
- The WebAssembly suite and extracted-site browser interactions passed. See `design-qa.md` and `PERFORMANCE.md` for the regression and measurement scope.

## Verification still needed on target hardware

- On macOS and Windows, exercise resize and scaling, Tab order, shortcuts, copy and paste, accessibility navigation and system IME candidate placement. Wine coverage leaves the native Windows and Qt checks open. macOS was outside this local round.
- Use an installed screen reader with the browser and native control trees to check dynamic announcements. Inspect text selection and editing with a real input method. Applications using scripts outside the bundled fonts must register glyph coverage.
- On a physical phone, measure sustained interactions and memory while dragging sliders and opening overlays. Local 2× and phone-width measurements use a desktop CPU.

Original Forma code is MIT licensed. The distribution includes the license and third-party notices with font terms. Keep these files with redistributed builds.
