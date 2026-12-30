# Moonrise Engine

A Rust component library and a small studio that runs as native desktop code or as WebAssembly. Both targets use the same Rust geometry, drawing, controls and spring solver. The current renderer uses tiny-skia on the CPU. The native host presents pixels using winit and softbuffer. The web host presents the same RGBA surface with Canvas 2D and mirrors control metadata to accessible HTML elements.

[Watch the accent mixer](proof/accent.mp4) · [Component reference](LIBRARY.md) · [Performance](PERFORMANCE.md) · [Release guide](RELEASE.md)

Try the [first control](studio/examples/first_control.rs) with `cargo run --locked --release -p forma-studio --example first_control`. The [setup guide](https://draysh.github.io/Forma/#/guide) shows how to move this window into your own application.

## Component website

From `engine`, run the following commands with Rust, Python 3.11+, Node.js and the desktop build dependencies. Linux needs the ALSA development package for the native example renderer.

```sh
rustup target add wasm32-unknown-unknown
./build-web.sh
node web/check.mjs
python3 -m http.server 5187 --bind 127.0.0.1 --directory site
```

Open [the homepage](http://127.0.0.1:5187/) and use Ctrl+K or ⌘K to search by component, method or example. The keycaps respond to A, S, D and F. The color menu changes the accent across previews. The gallery has [live components](http://127.0.0.1:5187/#/components), [full examples](http://127.0.0.1:5187/#/examples) and a [guide](http://127.0.0.1:5187/#/guide). A component title opens its own permalink with the Rust recipe.

The build also creates the standalone `Moonrise *.html` studies in this directory for offline use. The static site uses relative paths and hash navigation. For GitHub Pages, serve the contents of the generated `site/` folder or the extracted site archive at the site root or project subdirectory. Keep the covers, fonts, WASM, SDK and notices together. This website offers a source download. Review the SDK before making it public. Building and packaging run locally and do not deploy anything.

Edit the website shell in `web/` and the component collection in `studio/src/library/`. The build regenerates the searchable index, code and vector symbols from Rust. The cover images come from the release renderer in `studio/examples/website.rs`. Embedded controls use the same release module as the full studio. Old query links still open the studio. The generated self-contained HTML studies remain available for use without a server.

## Moonrise appearance panel

Run `cargo run --locked --release -p forma-studio -- --moonrise` from `engine`. After a web build, open `Moonrise Appearance.html` offline or use `studio.html?moonrise` on the local server.

Select the title to rename the profile. Drag the text-size marker or adjust it with the arrow keys. Hover a swatch to preview its accent, then select it to keep the change or press Escape to cancel. The toolbar copies the profile as JSON, exports a JSON file or resets the draft. **Apply changes** saves the Moonrise default locally when **Use as default** is checked. Uncheck it and apply to clear the saved default. The native app and each browser keep separate preferences.

Run `./record-moonrise.sh` with FFmpeg installed to reproduce the 60 fps demonstration. The recorder sends scripted pointer events to the same Rust view and draws a cursor over the resulting frames.

## Moonrise library

[Moonrise’s design language](MOONRISE.md) is Vampiric Vogue. A high-contrast italic masthead leads each spread. Controls use quiet silhouettes, steady type and one decisive motion per action.

Run `cargo run --locked --release -p forma-studio -- --library` in this directory. The web build also produces `Moonrise Library.html` and supports `studio.html?library`. Both open Couture, as do `--moonrise-library` and `?moonrise-library`. Use `--classic-library` or `?classic-library` for the original catalog. Open **Library** to search the 17 sections. Use the arrows to page through them and **Rust** to view the recipes. The catalog reads the local Moonrise profile on launch when available. Browsers may keep separate storage for individual offline files.

To use [Couture controls](LIBRARY.md#couture-controls) in an existing control tree, call `ui.set_couture(true)` before drawing. The core controls are matte. Glass remains optional on supporting surfaces. The style switch leaves your theme colors and input bindings in place. The Studio headings use a separate display face.

Moonrise sliders stay opaque even with translucency enabled. Ribbon lifts the track around the current value and bends with a drag. Use `ui.ribbon_slider` for a continuous range. For `ScaleTrack::Histogram`, allow 94 logical pixels of height. The default Silk curve joins the sample heights. Click or drag across the plot to select a discrete bin. Arrow keys adjust the selection after release.

Run `./record-moonrise-library.sh --collection` to regenerate the scripted 60 fps tour with FFmpeg. Use `--vogue` for the close-up interaction study. Use `./record-moonrise-library.sh --ranges` for the slider close-ups and examples in the preset editor and Appearance.

## Design system

[Open online](https://draysh.github.io/Forma/?system&glass=liquid) · [Watch the walkthrough](proof/system.mp4) · [Apply in Rust](LIBRARY.md#design-system)

Run `target/release/forma-studio --system --liquid` or open **Design system** in Commands. Click the observatory to scan for the next signal. Drag the Precise slider to tilt the dish and watch the receiver change between Seeking and Locked. This is a silent illustration.

- **Density** adjusts control height, gaps and padding. Try Compact in [Reel](https://draysh.github.io/Forma/?reel&glass=liquid&density=compact&corners=crisp&optics=clear&playful=off&ink=7ae7d2) or Spacious on the [receiver](https://draysh.github.io/Forma/?system&glass=liquid&density=spacious&type=large&corners=round&optics=frosted).
- **Text size** changes control type independently of spacing. **Corners** adjusts the outlines of buttons, fields, segments and switches. **Glass** changes the blur and transparency, with extra refraction control in Liquid. Choose a glass material under **Theme** to enable it.
- **Motion accents** switches optional gestures and secondary motion on or off. Core press feedback and selection transitions remain. The host can reduce motion independently.
- **Theme** opens the cabin preview for color, material and response. Choose **System** to return. Both screens export the full design with **Copy Rust**. The reset arrow restores the five system settings and keeps the accent, material, response and light mode.

Bookmark the served URL to keep the design. Desktop and offline edits stay in memory. Recreate the [still previews](proof/system-1280.png) with `cargo run --release -p forma-studio --example system` and the video with `./record-system.sh`.

## Cutroom

Run `target/release/forma-studio --player`, visit `#/examples/cutroom` on your local site or open the generated `Moonrise Player.html` offline. The player layout keeps Clips, Files and Preview in one sidebar on the right. To try the split editor, use `--cutroom` or `Moonrise Cutroom.html`.

Press **C** in the Cutroom editor or click the four corners next to the star for Cinema. The player uses the available window while keeping the original 16:9 picture. Switching focus to a call leaves Cinema open. Use **C** or **Escape** to restore your panels. The second sidebar shares a tab strip with the first when a separate panel would crowd a full-height 16:9 picture.

Press **V** in Cutroom or choose the grid in the Clips panel to open the full [clip library](studio/src/reel/cutroom/gallery.rs). Use `#/examples/clips` on a local server or open `Moonrise Clips.html` offline. Hover across a thumbnail to scrub its retained frames without seeking the editor. Click to open a clip, or use its corner checkbox to start a selection. Ctrl/⌘ toggles individual clips and Shift extends a range across pages. Space selects a focused thumbnail. Escape clears a selection. Use the star action to save the selection together. Right-click a card or choose its ellipsis for individual actions. Search and press Enter to edit the first result. The demo groups four sample takes per simulated day. Favourites and edits last for the session.

Press **Ctrl/⌘+F** in the library to search the current collection. Choose Coast, City, Forest or Balloons to narrow the results. On smaller screens the scene list moves into **Settings**. There you can adjust preview scrubbing, durations, corner actions, thumbnail size, grid lines and timecode. Auto fits at least three clips per row even at 300 px. Large uses fewer columns below 608 px. The three-column layout groups all takes together. Select three or more starred clips and choose Unstar to try the confirmation dialog. Undo restores just the stars that changed. Settings last for the session. On wide screens, try the preview card or click the thumbnail under **In editor** to resume the active edit.

Choose **Mixer** beside Timeline or press **M** outside a text field. All eight tracks share the same clip, playback, undo history and WAV export as the editor. Drag a grip for continuous gain with a short snap to 100%. The wheel moves one percentage point and the arrow keys move ten. Click **Editor** or press **M** again to return.

For a direct preview use `studio.html?cutroom&mixer&glass=liquid` or the generated offline `Moonrise Mixer.html`.

Hover over the filmstrip or a waveform to see the source picture and timecode. Drag the filmstrip to seek, the end grips to trim, or a waveform to offset one track by whole frames. Press **S** to split at the playhead, **X** to remove the current part and **Ctrl+Z** to undo. A brief highlight follows each affected section through the tracks. Reduced motion keeps the readouts and skips the animation.

From Mixer, open **Export settings** or press **A**. For a direct preview use `studio.html?cutroom&mixer&inspector&glass=liquid` or `Moonrise Export.html`. Choose 16-bit or 24-bit PCM and a sample peak level. **As mixed** keeps the editor signal. **Normalize** targets −1 dBFS and **Leave headroom** targets −6 dBFS. These two choices require audible samples. Export writes a mono 24 kHz WAV without changing playback or the edit history. Back in the mixer, quick export always uses 16-bit PCM as mixed.

Cutroom combines the [Reel](#reel) timeline and playback controls with a clip browser and preview settings. Each clip keeps its own edits during the session. Reloading clears them. The 4,096 sample clips are generated variations on four pixel scenes.

- Press **Ctrl/⌘+K** or **/** inside the workspace. Try **Stillwater 512**, **Show grid** or **Play from start**. Opening a clip reveals its page and focuses Play.
- Right-click a row or press its three dots for clip actions. Use the arrow keys to move and Escape to return. You can star a clip without switching away from your current edit.
- Press **B** for **Files**. Expand a folder or switch to the table and sort by name or ID. Type a filter and press **Enter** to open the first result. On a focused row, use the arrows, Page Up/Down, Home or End. The paging buttons also work on touchscreens.
- At 1030 px and up, drag tabs to either side, resize the side panels by their handles or press **[** and **]** to toggle them. Drag any clip from Clips or Files onto the player. Commands include **Move Files to the right** and **Reset workspace**. Narrower screens share one tab strip without changing the saved desktop arrangement.
- The browser stores panel layout and tree/table mode in local storage when available. Desktop stores them under the user configuration directory in `forma/cutroom-v1.json`. Reset workspace restores the default layout. Search text, edits and clip selection stay in memory.
- Use **H** for grid lines and **T** for source timecode. These and the frame shape affect only the preview. The transport shows edited time. See the [render timings](PERFORMANCE.md#cutroom-playback).
- The meter shows the peak of the current audio frame. **Export WAV** saves the edited mono mix at 24 kHz. This example has no external media import or video export.

## Reel

[Open online](https://draysh.github.io/Forma/?reel&glass=liquid) · [Watch 16 seconds with sound](proof/reel.mp4) · [Media controls](LIBRARY.md#media-tools)

Run `target/release/forma-studio --reel` or search for **Reel** in Commands. Linux desktop builds need the ALSA development files (`libasound2-dev` on Ubuntu or `alsa-lib` on Arch).

1. Press **Space** or click the scene to play or pause. Use **,** and **.** to step by one frame, and **R** to loop. The filmstrip shows source time. The playback bar counts the frames left in the edit.
2. Scrub the filmstrip, drag either end or press **I** and **O** to keep the current frame as the first or last frame. Press **S** to split. **X** removes the section marked under the filmstrip. Use **Ctrl/⌘+Z** to undo and add **Shift** to redo. Zoom with **+** and **−** and drag the grip below the tracks to pan.
3. Click **Audio 1–2 / 8** to cycle through pairs of tracks. Drag a waveform to shift its timing. Set gain from 0 to 200%, mute with the speaker or solo with **S** beside the track. The download button exports the edited mix as a 24 kHz mono WAV.
4. Open **Clips** with the grid button on narrow screens. Page with the arrows or wheel. Shift-click selects a range and Ctrl/⌘-click toggles a clip. Star a selection and use the filter to see favorites.

The 4,096 entries are seeded variations on four original pixel scenes. Each clip lasts 12 seconds at 24 fps and keeps its own history for the session. Closing or reloading discards edits and stars. This example uses generated audio and images only. Real footage, video export and host application integration are outside this phase.

Run `cargo run --release -p forma-studio --example reel` for screenshots or `./record-reel.sh` to recreate the walkthrough with FFmpeg.

## Postcards

[Open online](https://draysh.github.io/Forma/?postcards&glass=liquid) · [Watch the walkthrough](proof/postcards.mp4) · [Desktop controls](LIBRARY.md#desktop-components)

Run `target/release/forma-studio --postcards` or search for **Postcards** in Commands. Click the scene or press **T** to send the train over the bridge. Try **Palette**, type “teal” and press Enter. Drag the short grip beside the sidebar or use its arrow keys. The sidebar can collapse to icons. Under 830 px it becomes a tab strip.

- **Details** edits the filename and up to three tags. Enter adds a tag. Click a chip to remove it.
- **Shortcuts** records a letter or digit with optional Shift. G and L stay available for the studio materials. Keypad digits have their own bindings. Capture needs a keyboard and applies only inside this workspace.
- **Export** accepts integer pixel scales from 1 through 8. The up and down arrows step the field. Edits cancel an unfinished export. The PNG uses the saved train position and settled lighting even during a trip.
- **More actions** and right-click on the scene offer open, save and reset. Ctrl/⌘+S saves a JSON preset. Ctrl/⌘+Z undoes and Shift+Ctrl/⌘+Z redoes when a field is inactive. Reloading discards unsaved work. Downloads and opened files stay local.

Run `cargo run --release -p forma-studio --example postcards` for screenshots or `./record-postcards.sh` for the 15-second interaction recording.

## Nightfall

Visit `?nightfall`, open `Moonrise Nightfall.html`, search **Nightfall** in Commands or run `target/release/forma-studio --nightfall`. [Watch 15 seconds of interaction](proof/nightfall.mp4) or regenerate the video with `./record-nightfall.sh`.

Tap the skyline to pulse the tower beacon. Switch a layer off and on to preserve its level. Try Compact, Standard and Spacious. Scroll inside the layer list or drag the scrollbar on desktop. Narrow screens put all seven rows in the normal page scroll. **Save scene** or Ctrl+S / ⌘S keeps the current settings. **Revert** restores the last save. **Reset** asks before restoring the original defaults and leaves the saved version available until the next save.

A served bookmark stores the seven saved levels and switches in the URL. Density is a view preference and resets on reload. Offline HTML and native saves last for the current session. See the [shared Rust API](LIBRARY.md#application-foundations) and the [optional Qt Quick host](qt/README.md).

## Theme studio

Open `Moonrise Theme.html`, visit `?theme&glass=liquid` or run `target/release/forma-studio --theme --liquid`. The header color menu and command search also open Theme studio. [Watch the walkthrough](proof/theme.mp4) or render it with `./record-theme.sh`.

Switch the cabin lights and drag the sky slider to try a real switch and Precise slider over the water. Compare Solid, Glass and Liquid with Fluid, Balanced or Precise response. Choose **Mix color** to open the accent mixer, then **Theme studio** to return with your new ink. **View library** applies the settings across the catalog. **Copy Rust** gives you a [portable configuration function](LIBRARY.md#apply-a-theme).

On the served site, the URL remembers the theme. Try `?theme&glass=liquid&ink=7ae7d2&response=fluid&light`. The scene settings stay local to the preview.

## Accent mixer

The studio defaults to Crimson (`#FF1744`) on near-black (`#060607`). Light mode uses `#CE0036`. The [eight preset pairs](src/tokens.rs) also include Ice, Mint, Lime, Peach, Rose, Neutral and Iris. For custom colors, Moonrise adjusts HSL lightness only when the accent needs more contrast on the current background. The original seed remains available for copying.

Open `Moonrise Accent.html`, go to `?accent&glass=liquid` or run `target/release/forma-studio --accent --liquid`. Find it under the header color menu, Pickers or Commands. [Watch the mixer](proof/accent.mp4) or render the clip with `./record-accent.sh`.

Drag the three sliders, choose a swatch, type a hex value or tap **Remix** to try another hue. **Copy hex** exports your original color. **View controls** opens the catalog with that accent. When an exact color would be hard to read on the theme background, **UI tint** shows the adjusted value used by the controls.

A custom color travels in the served URL. For example, try `?keyboard&glass=liquid&ink=7ae7d2` or `target/release/forma-studio --keyboard --liquid --ink=7ae7d2`. The [Rust binding](LIBRARY.md#mix-an-accent) keeps the illustration optional.

## Command menu

Open `Moonrise Commands.html`, visit `?library=12&glass=liquid&commands` or run `target/release/forma-studio --commands --liquid`. [Watch the interaction](proof/commands.mp4) or regenerate the clip with `./record-commands.sh`.

Press **Ctrl+K** or **⌘K**, or use **/** outside a text field. Try **time picker**, **Canvas::progress_ring**, **Ice accent** or **Quiet hours**. Up and Down move the selection. Enter runs it. Esc returns to the previous view. The [binding example](LIBRARY.md#command-menu) shows how to supply your own actions and preview.

## Liquid preview

Open `Moonrise Liquid.html`, visit `?classic-library&glass=liquid` or `?keyboard&glass=liquid`, or run `target/release/forma-studio --classic-library --liquid`. Outside text fields, **L** compares Liquid and the original Glass. **G** switches the current glass style off and on. Both are opt-in.

For standalone controls set both `ui.theme.glass` and `ui.theme.liquid` to true. Draw onto an opaque background. Forward pointer moves within controls for the local reflection. Reduced motion suppresses the moving reflection. The lens samples the current Rust drawing surface, so it only sees content painted earlier in the frame. The studio slightly concentrates the ambient accent light behind the controls.

Try the dock in `?classic-library=12&glass=liquid`, pet the cat, and switch between **Reference** and **Examples**. Each of the 17 sections includes usage notes and copyable Rust. Try `?volume&glass=liquid` or `--volume --liquid` to see the same volume row bound to two ranges. The [embedded example](web/embed.html) receives the current output using same-origin messages.

## Quiet hours

Open `Moonrise Quiet Hours.html`, visit `?quiet&glass=liquid` or run `target/release/forma-studio --quiet-hours --liquid`. Find the same picker in **Pickers → Time picker**. [Watch the interaction](proof/quiet.mp4) or regenerate the clip with `./record-quiet.sh`.

Scroll, drag, tap a neighboring number or select the center and type a value. Tap the sky to shift by 12 hours. The [binding example](LIBRARY.md#pick-a-time) covers input and state. The exported JSON describes local wall times and start days. Equal endpoints mean a full day. Empty start days mean no repeats. The artwork follows a stylized day and night cycle. No system settings change.

## Focus timer

Open `Moonrise Focus.html`, visit `?focus&glass=liquid` or run `target/release/forma-studio --focus --liquid`. The catalog footer opens the same example. Watch the [13-second recording](proof/focus.mp4) or reproduce it with `./record-focus.sh`.

Start a session and switch scenes. Tap the dial to send a shooting star. Each scene reacts, and the sky settles after the short animation. The app keeps time during catalog navigation. Adjusting the duration resets the session. The timer is silent and lives only until the app closes or the page reloads.

## Glass preview

Open `Moonrise Glass.html`, visit `?classic-library&glass` or `?components&glass`, or run `target/release/forma-studio --classic-library --glass`. Press **G** outside a text field to compare finishes on the same screen. The default stays unchanged.

In a standalone project, set `ui.theme.glass = true` after choosing your theme. Draw the background first so the surfaces can sample it. The studio adds a soft wash of the current accent behind the controls. Both the blur and highlights are rendered on the CPU.

## Spring editor

The desktop binary and `Moonrise Engine.html` open the Couture catalog. For the spring editor, run `target/release/forma-studio --spring`, visit `?spring` or open `Moonrise Spring.html` in a browser. The standalone file embeds the release module. The studio starts in dark mode. The sun changes the surface, and the color control opens seven accents.

- Choose **Bouncy** or drag the stiffness and damping sliders. Drag the dotted curve to scrub time.
- Press **A**, **S**, **D** or **F** on the keyboard or use the on-screen keys. Hold two together. Turn **Use tuned spring** off to compare the fixed release. The editor itself keeps its normal response.
- Use Tab and Shift+Tab to move between controls. Arrow keys move focused sliders. Enter and Space activate buttons.
- **Copy CSS** exports the current motion as a sampled CSS transition. **Copy Rust spring** exports the matching Rust constructor. Both are motion snippets.
- **Reduce motion** suppresses automatic playback and travel. The web adapter also respects the browser preference. Replay remains an explicit action.

## Component library

Open the [catalog](https://draysh.github.io/Forma/?library), `Moonrise Library.html` or run `target/release/forma-studio --library`. Open **Library** to browse the sections. Search by example title and press Enter. See the [API map, usage and 17-section index](LIBRARY.md), [classic tour](proof/library.mp4) and [independent export panel](examples/export_panel.rs).

## Preset editor

Open [Components](https://draysh.github.io/Forma/?components), the self-contained `Moonrise Components.html` or `forma-studio --components`. The editor uses Couture. The [nine-second recording](proof/components.mp4) shows the earlier Balanced version.

- **Play** runs the waveform. Choose the waveform and playback speed from the two dropdowns. Drag **Amplitude** and change the three switches to control the wave's shape. The heart marks the current preset as a favorite.
- Edit the preset name and tag. **Copy preset** exports the current settings as JSON. Changes last for the session. **Reset** restores the starting values.
- Use Tab, the arrow keys, Enter and Escape to navigate menus. The host forwards editing commands to the shared single-line fields. Selection offsets in `TextField` count Unicode scalar values.
- The comparison view retains the separate slider treatment for each finish.

Use `ui.action_button`, `ui.text_input`, `ui.checkbox` and `ui.dropdown` in layout order. Paint the matching `ui.dropdown_menu` after the other controls, passing a distinct starting ID with room for one ID per option. Keep the text fields and chosen values in application state. See the [editor](studio/src/components.rs) for an example.

**Preview effects** plays the current waveform settings. The optional legacy `Kitten` and `Canvas::pixel_frame` APIs remain available to existing applications.

## Compare motion

Start with [the isolated controls](https://draysh.github.io/Forma/?controls), `Moonrise Controls.html` offline, or `forma-studio --controls`. **Play motion** runs one short sequence, restores the starting values and returns to idle. Changing a control interrupts the sequence. **F** flips Fireflies here. **Show landscape** brings the lake back with the same settings. The mountain icon does this on narrow screens. The [seven-second recording](proof/controls.mp4) also shows a direct drag. Rebuild it with `./record-controls.sh`.

Open [the interaction study](https://draysh.github.io/Forma/?materials), run the desktop binary with `--materials`, or open `Moonrise Materials.html` offline. The three columns share a time of day, starlight level and firefly state. **A**, **S** and **D** select dusk, night and dawn. **F** or a click on the landscape launches shooting stars. Pause freezes ambient motion. Reduced motion also disables the shooting stars and spring transitions.

The landscape is drawn in Rust and lives in the studio. To use the same controls without it, call `ui.finish_as(forma_engine::Finish::Balanced)` before drawing the controls. The other options are `Fluid` and `Precise`. A linked slider animates external updates while its own drag tracks the pointer immediately. Balanced has a dotted rail and softly squared thumbs. The rail lifts into a wave in motion and settles flat. A switch stretches in flight and settles into a circle. Run `./record-study.sh` to recreate the [eight-second comparison](proof/study.mp4).

## Judge the controls on their own

Open [Keyboard](https://draysh.github.io/Forma/?keyboard), launch the binary with `--keyboard`, or open `Moonrise Keyboard.html` offline. The panel and the main studio share settings during the session. **Copy style** exports the Rust `KeyStyle` expression for the current spring, inset and ripple. **Reset** resets these three settings, leaving your theme and motion preference alone. A reload starts with the defaults.

Hold a key to see the face contract in place. Switch between Soft and Bouncy and release the same key. Pick up a switch at its thumb, reverse halfway and let go. Turn Reduce motion on to compare the stationary states. The [nine-second film](proof/feel.mp4) comes from deterministic events fed through the Rust controls at 60 fps. Run `./record-motion.sh` with FFmpeg to recreate it.

## Build from this directory

Use a Rust toolchain with the wasm32-unknown-unknown target, Python 3 for the standalone HTML and Node for the WebAssembly check.

```sh
cargo run --locked --release -p forma-studio
./build-web.sh
python3 -m http.server 5187 --bind 127.0.0.1 --directory site
```

Open [the local studio](http://127.0.0.1:5187/). The static files in `site/` use relative URLs. The web build regenerates the standalone HTML files. Neither build reads the earlier Svelte prototype.

## Reuse a control

Use `ui.toggle`, `ui.slider` and `ui.linked_slider` for the unmarked controls. For a switch with an icon, pass `Some(Glyph::Moon)` to `ui.toggle_with_icon`. Each choice applies to a single control. Both versions use the same input handling and stop animating at rest. The switch also accepts a custom glyph with nine rows of nine bits. The same glyphs work with `ui.segments_with_icons`. Labels stay separate from the artwork so the host can expose them to assistive technology. These examples assume a retained controls instance and an open frame.

```rust
use forma_engine::{rect, Finish, Glyph};
ui.finish_as(Finish::Balanced);
ui.segments_with_icons(&mut canvas, 10, rect(20., 20., 360., 48.),
    &["Dusk", "Night", "Dawn"], &[Glyph::Sunset, Glyph::Moon, Glyph::Sunrise], Some(1));
ui.slider(&mut canvas, 13, rect(20., 84., 360., 44.), "Volume", (0., 100.), 68.);
ui.toggle(&mut canvas, 14, rect(20., 144., 360., 46.), "Quiet hours", true);
```

Add a path dependency on the directory containing this README. The library has no dependency on the studio.

```toml
[dependencies]
forma-engine = { path = "../engine" }
```

Keep a Controls instance across frames, route input to it and give each component a stable numeric ID. Use the returned actions to update application data. [The independent example](examples/preferences.rs) draws a volume row using only the library. It can be run with `cargo run --release --example preferences`. The [studio view](studio/src/view.rs) is the complete interactive example. For a web or Qt project, the current unit of reuse is an embedded Rust-rendered surface. Direct Svelte and QML widget bindings are future integration work.

For a keyboard row, the only application inputs are labels, geometry, IDs and a style. This example assumes a retained `ui: Controls` and an initialized `canvas: Canvas` with the host surface already painted.

```rust
use forma_engine::{rect, KeyStyle, Spring};

let style = KeyStyle {
    travel: 2.0,
    release: Spring::new(320.0, 12.0),
    backlight: true,
};
ui.begin(dt_seconds);
ui.key_row(&mut canvas, 100, rect(20., 20., 400., 110.), &["A", "S", "D", "F"], style);
ui.finish(&mut canvas);
```

Reserve IDs 100 through 103 for this row. Feed pointer move, down, up and cancel through `ui.pointer` with phase 0, 1, 2 and 3 respectively. Feed each key down and key up to `ui.key(id, down)`. The row manages its ripple and inset. The existing KeyStyle fields `backlight` and `travel` govern those effects. Store values for sliders and toggles in application state and update them on `Action::Set` or `Action::Activate`. Redraw on input and while `ui.moving` is true. Set `ui.reduced` from the host preference.

The shared `Feel` defaults separate press, return, selector glide, switch response and hover. Set `ui.theme` to change the accent, or use `Theme::new(false, 0x86e6bb)` for a dark mint theme. The Couture catalog reads its surface preference from the Moonrise profile. Bare library controls use solid colors until the host chooses a material. All three surface treatments keep fixed hit targets through motion.

| File | Edit here for |
| --- | --- |
| src/controls.rs | Keycaps, switches, selectors, sliders, focus and press handling |
| src/fields.rs | Single-line text, checkbox, menu and icon buttons |
| src/glass.rs | Backdrop sampling, optical effects and bounded material cache |
| src/time.rs and studio/src/quiet.rs | Time picker and overnight schedule example |
| src/countdown.rs and studio/src/focus.rs | Clock model and interactive timer |
| src/volume.rs and studio/src/mixer.rs | Volume model, shared row and usage example |
| studio/src/accessibility.rs | Native AccessKit roles, states, focus, bounds and actions |
| src/kitten.rs | Optional kitten, firefly path and pet interaction |
| src/icons.rs | 102 named icons in 17 groups, with the original pixel artwork available through Canvas::pixel_frame |
| src/symbols.rs | Shared vector contours, gestures and playback transitions |
| src/pixel.rs | Pixel glyphs, moving slider trails and switch artwork |
| src/material.rs | Fluid, Balanced and Precise profiles |
| src/motion.rs | Feel defaults, spring dynamics and CSS sampling |
| src/paint.rs | Font metrics, text rasterization and drawing primitives |
| studio/src/lib.rs and view.rs | Shared catalog, theme, layout and interaction rules |
| studio/src/main.rs | Native host |
| studio/src/web.rs and web/host.js | WebAssembly exports and browser host |

## Reproduce the checks

```sh
cargo test --locked --workspace --release
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo run --locked --release -p forma-studio -- --smoke
cargo run --locked --release -p forma-studio --example proof
cargo run --locked --release -p forma-studio --example materials
cargo run --locked --release -p forma-studio --example controls
cargo run --locked --release -p forma-studio --example components
./record-components.sh
./build-web.sh
node web/check.mjs
```

The smoke check opens a native window and exits after presentation. The proof example writes the native rendering to PNG files in `proof/` and times 180 warm frames. This timing excludes window presentation, web overhead and input latency.

## Input and accessibility

The browser mirrors labels, roles, values and focus into HTML. During IME composition it leaves the browser in charge of the marked text and sends preview updates to Rust. The native host sends winit preedit and commit events to the same TextField. AccessKit publishes the current hit list when requested. Its actions include focus, activation, scrolling into view, changing slider values and editing text. The adapter does not provide complete screen-reader navigation within text runs.

## Limits

The studio still draws a full output bitmap during motion. Liquid reuses unchanged material tiles within an 8 MiB data budget per Fonts instance. The lake wakes periodically for ambient motion until paused. Editable text and international labels use Swash and Unicode bidirectional layout. Caret movement is logical by grapheme. The included fonts are primarily Latin. Register additional fonts with `Fonts::add_fallback` for broader coverage. Multiline editing remains outside these single-line controls. The [release guide](RELEASE.md) lists outstanding physical device, IME, accessibility and platform checks.

Space Grotesk and Outfit are bundled with their [Space Grotesk license](assets/OFL-spacegrotesk.txt) and [Outfit license](assets/Outfit-LICENSE). The studio embeds the crescent and horizon artwork from the selected concept. The library does not include that artwork.
