# Moonrise local release

Moonrise keeps the Forma crate names, executable and archive names for compatibility. The SDK guide (`GETTING_STARTED.md` at the archive root) starts with a single Couture slider. Extract each archive into its own empty directory.

## Local 0.1.0 packages

The engine and Studio share version 0.1.0. The packager reads both manifests and checks they match. Find the following archives under `engine/dist/forma-0.1.0/` after packaging with the Windows option. Desktop archives are unsigned local builds. The [website](https://draysh.github.io/Forma/) includes the source SDK.

| Archive | Use |
| --- | --- |
| `forma-0.1.0-sdk.zip` | Extract at a new root. Use the Cargo workspace in `engine/` and keep the adjacent LICENSE. Includes Rust source, lockfile, examples, tests, Qt adapter, fonts, artwork, notices and web build files. Generated previews, recordings and third-party crate sources are excluded. |
| `forma-0.1.0-site.zip` | Serve the extracted directory over HTTP. |
| `forma-0.1.0-linux-x86_64.zip` | Extract and run `./forma-studio --reel`. |
| `forma-0.1.0-windows-x86_64.zip` | Extract and run `.\forma-studio.exe --reel` in PowerShell. This local build uses MinGW. |

For a Rust consumer, keep the extracted source together and add a dependency such as `forma-engine = { path = "../forma-0.1.0/engine" }` under `[dependencies]`, adjusting the path to your copy. Start with `engine/examples/preferences.rs` or `engine/qt/test/`. Studio is optional.

Check `SHA256SUMS` with `sha256sum -c SHA256SUMS` inside the version directory. The checksums detect damaged or mismatched archives. They do not authenticate the publisher.

## Verify the portable bundle

From `engine/`, run `python3 tools/package.py --sdk-only --smoke-sdk` to build and check `site/forma-sdk.zip`. Extract into an empty directory. Keep the files in `engine/portable/` together. Its `manifest.json` records version and hashes for the generated assets. Use Qt 6 tools from the extracted root to preview the offline controls and check the symbols.

```sh
qml engine/portable/Controls.qml
qmltestrunner -input engine/portable/tst_symbols.qml
cd engine
cargo run --locked --example surfaces
```

Inspect `proof/surfaces.png` to compare solid, translucent and refractive faces on the same scenery.

## Try the components

After running `./build-web.sh`, open `Moonrise Library.html` to browse all 100 Couture examples offline. Choose **Library** to find a component. Choose **Rust** and select a method to copy its drawing function. Use `--classic-library` for the older layout.

The desktop package contains the native executable for the named host. Extract it alongside the notices. On Linux, launch the catalog with the following command.

```sh
./forma-studio --library
```

Open the design system with `./forma-studio --system --liquid`, `?system&glass=liquid` or `Moonrise System.html`. Adjust density, text size, corners, glass clarity and motion accents. Use **Theme** for color, material and response. **Copy Rust** exports both groups of choices. Bookmark the served URL to save the combination. Native and offline previews retain edits only for the session.

Open Reel with `./forma-studio --reel`, `?reel` or `Moonrise Reel.html`. Press Space to start playback. Drag the filmstrip ends to trim or drag a waveform to shift its timing. The download button saves the mix as WAV. All clips are generated locally and edits last for the session. Web playback uses Web Audio. Desktop uses the default audio device through CPAL and needs the ALSA library on Linux.

Open Postcards with `./forma-studio --postcards`, `?postcards` or `Moonrise Postcards.html`. Use the three dots to open or save a JSON preset. **Export** produces a PNG. Desktop uses a platform file dialog and web uses the browser’s file chooser and downloads. Save a preset before closing the app to keep your edits. On Linux the file dialog needs a working desktop portal.

Open Nightfall with `./forma-studio --nightfall`, `?nightfall` or `Moonrise Nightfall.html`. Use **Save scene** to update the served URL with the layer settings. Native and offline saves are session-only. The optional Qt Quick host and its test bridge live in the source tree and add no Qt dependencies to this package.

Open Theme studio with `./forma-studio --theme --liquid`, `?theme&glass=liquid` or `Moonrise Theme.html`. **Mix color** opens the accent mixer and **Theme studio** brings your color back. **Copy Rust** exports accent colors, material, response and the selected light or dark mode. On the served site, bookmark the URL to keep these choices across reloads.

Open the accent mixer with `./forma-studio --accent --liquid`, `?accent&glass=liquid` or `Moonrise Accent.html`. Seed any view using `--ink=7ae7d2` on desktop or `&ink=7ae7d2` in a query. Six hex digits update the preview as you type. Press Enter to expand a three-digit value. **Copy hex** returns the original sRGB color, even when **UI tint** shows an adjusted value. Custom colors are recorded in the served URL. Standalone HTML and desktop edits last for the current session.

The command menu opens with `./forma-studio --commands`, `?library=12&commands` or `Moonrise Commands.html`. Use Ctrl+K, ⌘K or the search icon to reopen it. The slash shortcut works outside a text field. Type a title or a Rust method, move with the arrow keys and press Enter. Press Esc to dismiss.

Open the schedule example with `./forma-studio --quiet-hours`, `?quiet` or `Moonrise Quiet Hours.html`. Tap the sun or moon to shift a time by 12 hours. The weekday buttons select start days. **Copy JSON** exports the local schedule, with matching endpoints interpreted as 24 hours. Closing the example discards unsaved edits. System notification settings stay unchanged.

Start the focus timer with `./forma-studio --focus`, visit `?focus` on the static site or open `Moonrise Focus.html` offline. Switch scenes while the timer runs. Changing duration resets it. There are no sounds or system notifications. Reloading the page or closing the app ends the session.

Other entry points include `--volume`, `--components`, `--keyboard`, `--materials` and `--controls`. Outside text fields, **G** enables or disables glass. **L** compares the two glass treatments. Focus, Quiet Hours, Volume, Reel, Player, Cutroom, Postcards and Nightfall open in solid Couture. Use `--reduce-motion` on desktop to limit animation. Use `--classic-workspace` with the workspace flag or append `&classic-workspace` to the corresponding Studio query to compare the older layout. Use `--solid` or `?glass=solid` for opaque surfaces and `--glass` or `?glass` for standard glass. **Tab** and **Shift+Tab** move between controls, arrow keys move the focused slider, and Space or Enter activates a focused button.

## Static site

Extract `forma-site.zip` at the site root or a repository subdirectory, retaining its directory layout. Serve it over HTTP. The default entry is the Moonrise homepage. The component catalog, examples and guide use `#/components`, `#/examples` and `#/guide`. The site includes a public source download matching the versioned SDK. Rebuild the website whenever SDK files change before creating the release archives. Legacy query links open the full studio. Append `?library=12` for the Motion section, `?components&glass=liquid` for the preset editor or `?volume` for the volume fixture. The included `embed.html` demonstrates focus passing between host controls and a same-origin embedded component. Its output follows the simulated level. No system volume changes occur.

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

For the player-first example, use `--player`, `studio.html?cutroom&player` or `Moonrise Player.html`. Existing `--cutroom` opens the two-dock workspace. To profile the 4,096-file list after building, use `cargo run --locked --release -p forma-studio --example workspace_profile -- --soak` and `node web/workspace-profile.mjs --soak`.

## Review the release inventory

Before packaging, review changes to `tools/package-files.txt`. It lists public source, asset, test and example paths relative to `engine/`, one per line. Add new modules explicitly. Keep local integrations, recordings and scratch files out. The packager defines the remaining manifests, notices, generated assets, Qt files and site covers in `tools/package.py`. It rejects unexpected archive entries, missing sources and symlinks. Review the content of listed files separately.

For a host-only build, omit the Windows cross-build and run `python3 tools/package.py` without `--windows`. Run `python3 tools/package.py --verify --smoke-sdk` against the same checkout. Test the complete extracted SDK with `cargo test --workspace --locked --release` in its `engine/` directory, especially after adding modules. The smoke check exercises only a standalone engine consumer.

## Previous local verification

- The release workspace tests passed on Linux x64 and on the Windows x64 GNU build under Wine. The ignored visual refresh only updates references on request. Reel presented a 1280 × 1440 window in both runs. The Windows MSVC release workspace also passed a cross-target type check.
- Qt 6.12.1 passed offscreen input and accessibility checks at three scale factors on Linux. See `qt/README.md`.
- The WebAssembly suite and extracted-site browser interactions passed. See `design-qa.md` and `PERFORMANCE.md` for the regression and measurement scope.

## Verification still needed on target hardware

- On macOS and Windows, exercise resize and scaling, Tab order, shortcuts, copy and paste, accessibility navigation and system IME candidate placement. Wine coverage leaves the native Windows and Qt checks open. macOS was outside this local round.
- Use an installed screen reader with the browser and native control trees to check dynamic announcements. Inspect text selection and editing with a real input method. Applications using scripts outside the bundled fonts must register glyph coverage.
- On a physical phone, measure sustained interactions and memory while dragging sliders and opening overlays. Local 2× and phone-width measurements use a desktop CPU.

Original Forma code is MIT licensed. The distribution includes the license and third-party notices with font terms. Keep these files with redistributed builds.
