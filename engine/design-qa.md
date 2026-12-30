# Forma Engine design review

final result: passed

Scope is the shared control proof for Linux and WebAssembly. Compared the earlier tactile study and the [985 px native render](proof/985.png) side by side at equal width. The live page is taller to accommodate the keyboard. Checked the [browser studio](http://127.0.0.1:5187/) in a desktop viewport and a 390 px viewport. Reviewed captures of the native renderer at 320, 390, 560, 755, 985 and 1280 px. The layout tests cover two additional widths.

| Severity | Observation | Check after correction |
| --- | --- | --- |
| P1, fixed | The initial curve displayed displacement with its sign reversed. | The second comparison showed the trace rising from rest, peaking above its endpoint and settling. The plotted samples and key response agree at four simulation rates. |
| P2, fixed | The smallest two-column hero placed the crescent close to the key edge. | Adjusted artwork scale for 560–639 px and checked the 560 px capture. The single-column variant places the satellite below the CTA. |
| P2, fixed | A second key press could replace an earlier hold. Very short taps could skip the pressed frame. | Independent keyboard states, a short stroke for taps between frames, and travel stops pass native tests. Physical F triggered playback in the browser. |

## Surfaces and interaction

- The square mark, Space Grotesk display lettering and Outfit labels retain the hierarchy of the original. The halftone crescent and horizon stay in the studio. The hero remains readable on dark and light backgrounds.
- The segmented well has a recessed surface, the readout floats beside the curve and the [pressed key](proof/pressed.png) loses its lower edge as it travels. Focus and hit targets remain stationary. The [independent preferences example](proof/preferences.png) renders without the catalog.
- In the browser, selecting Bouncy and dragging the damping slider cleared the preset. Dragging the graph put both time values at 517 ms. Checked Mint on light mobile and restored dark Iris. Native window smoke check presented at 1280 × 1440.
- Seven Rust tests, release WebAssembly checks, formatting and Clippy passed. Motion tests cover cancellation, interruption, reduced motion and return to idle. The CPU timing harness measures drawing only.
- Follow-up work includes screen-reader testing, native accessibility, numeric entry, real application embedding, Windows and macOS. The reference's docs and search navigation are deferred. The studio exposes Rust and CSS copy actions for the spring.

## Materials and motion follow-up

final result: passed

Compared the original and revised Rust renders side by side at 985 px. The hero, spring layout and footer retain their proportions. The keyboard row, floating slider grips, switch and selector now also appear in a [panel without studio artwork](proof/keyboard-press.png). Checked the [light panel](proof/keyboard-light.png), the [320 px version](proof/keyboard-320.png) and the [independent audio example](proof/preferences.png). Reviewed frames 33, 121, 248 and 311 in the [60 fps recording](proof/feel.mp4).

- P2 fixed. The first 754 px panel required scrolling to see the bottom of Copy style on a short screen. Reduced vertical spacing and verified the panel fits in 708 logical pixels.
- P2 fixed. The first surface treatment took roughly 5.6 ms per warm frame. Filling one color per scanline and shading only the perimeter outside the face brought a release run to a median of 1.45 ms, p95 1.74 ms over 180 frames at 1280 × 2161. These numbers only cover CPU drawing.
- Browser tests included dragging Backlight off, choosing Bouncy, adjusting travel from 7 to 3 px, copy feedback and Reset. Native Linux opened the keyboard panel and presented a 1280 × 1440 frame.
- Eleven Rust tests include switch reversal and cancellation, off-center thumb pickup, disabled motion, keyboard layout bounds, the exported style and simultaneous key presses. The WebAssembly check exercises both views and compares the embedded modules to the release binary.

No open P0, P1 or P2 findings in this scope. Hardware input latency and Windows/macOS behavior remain unmeasured.

## Linked interaction study

final result: passed

The current direction replaces the physical surfaces in the earlier studies. The pre-change Rust studio at /tmp/forma-before-comparison/1280.png and keyboard at /tmp/forma-before-comparison/keyboard-390.png supplied the layout and typography references. The current [studio](proof/1280.png) and [keyboard](proof/keyboard-390.png) use the same 1280 × 2161 and 390 × 708 logical canvases at 1×. Full pages were compared in /tmp/forma-oldnew.png at equal 530 px widths. The keyboard region and the new [phone layout](proof/materials-390.png) were placed together at 1× in /tmp/forma-qa2.png. The studio retained its crescent and horizon. The new scene is original and appears only in the comparison.

- P1 resolved. The first comparison leaned into thick edges, grooves and raised surfaces. The updated keyboard has flat fills, a fixed hit target and a small centered press. The original and revised phone views show the change directly.
- P2 resolved. The first dawn and dusk renders almost completely hid the disk behind the hills. Raised its endpoint and compared /tmp/forma-hours.png with /tmp/forma-hours2.png. The [dawn](proof/materials-dawn.png) and [dusk](proof/materials-dusk.png) images use 1440 logical pixels at 2×, shown at equal widths for comparison. The sun now remains visible at both endpoints.
- P2 resolved. After a delayed frame a switch could start a stale accent animation. Elapsed time now counts toward its lifetime. The linked sliders expose the target value immediately while each displayed position catches up.
- The [desktop view](proof/materials-1360.png) is 1360 × 761 at 1×. Reviewed frames 43, 85, 184 and 309 in the [60 fps clip](proof/study.mp4). Browser checks included dusk, night, changing starlight from 68% to 18%, disabling fireflies and clicking the sky. No browser warnings or errors observed. Linux presented the study at 1280 × 1440. All twelve Rust tests and the release WebAssembly checks passed.
- The mobile view stacks the three groups. Testing covered responsive Rust renders and the WebAssembly interface. No physical phone, Windows or macOS run.

## Component motion in isolation

final result: passed

The reference files are the previous dark renders in /tmp/forma-original-plain/. The earlier materials-1360.png and [new study](proof/materials-1360.png) are both 1360 × 761 at 1×. The combined full-view comparison is /tmp/forma-original-plain/final.png with both images normalized to 930 px width. The 1280 × 2161 catalog views are side by side in studio.png in that directory. The [isolated controls](proof/controls-1360.png) omit the lake intentionally. Phone evidence in compare-phone.png puts both versions of the keyboard at 390 × 708 alongside the 390 × 952 controls at 1×. Also checked 300 px and the 860 px column breakpoint.

- P2 fixed. Initial small icon gaps were uneven, and the same cat appeared twice in the keyboard settings. Rebalanced the icon padding, gave the second switch a moon symbol and added an option to supply a custom glyph. The revised phone comparison shows both icons and the label spacing. The switch now keeps foreground contrast during travel.
- P2 fixed. The first slider trail flipped sides abruptly on direction changes. The trail now crossfades between directions while the star tracks the chosen value. Reviewed frames 43, 73, 282 and 370 of the 60 fps [controls film](proof/controls.mp4) in reel.png. The keys.png crop shows the ripple across adjacent keys at frames 34, 37 and 62 of the keyboard film.
- Tested the local browser preview with the lake hidden. Playback started, dragging interrupted playback and changed Starlight to 31%, switching off Fireflies carried across views and browser Back returned to Controls. No browser warnings or errors observed. The Linux smoke check presented a 1280 × 1440 frame.
- Fourteen Rust tests passed. Release WebAssembly checks include the isolated route, interruption and offline build. Clippy passed for native and WebAssembly. Physical phone hardware, Windows and macOS remain untested.

## Balanced with optional illustration

final result: passed

Compared the previous and current 1360 × 560 studies in /tmp/forma-before-refined/comp.png. The same directory contains phones.png for the two 390 px views, studio.png for the 1280 px catalog, lake.png for the 1360 px landscape and reel.png for frames 43, 73, 282 and 374 of the [recording](proof/controls.mp4).

- The slider dots now shrink as they meet the thumb. The switch leaves a brief pixel trace. The [Balanced loop](proof/balanced.gif) shows the default appearance, with both illustrated variants reserved for the central landscape example.
- Dragging Starlight to 32% and turning Fireflies off in the browser updated all three columns. Opening the landscape kept those values and showed the sleeping cat and comet only on Balanced.
- All 15 Rust tests passed, including frame equality after settling and with motion reduced. Native and WebAssembly Clippy, release module checks and the Linux presentation smoke test passed. Mobile layouts were reviewed as renders. Physical phones, Windows and macOS were not tested.

## Balanced components and Precise slider

final result: passed

Compared the [1120 px editor](proof/components-1120.png), 780 px layout, [light theme](proof/components-light.png) and open menu alongside the [390 px editor](proof/components-390.png), 300 px and 639 px layouts and standalone keyboard. The working comparisons are in /tmp/forma-components/desktop.png and mobile.png. Checked [animation](proof/components.gif) frames 45, 74, 91 and 142 together in loop.png.

- The first dropdown originally extended past the bottom of the browser. Menus now open toward the larger available space. Increased row padding and reviewed the [final open state](proof/components-open.png) in the browser at 1265 × 712. All three options were visible without scrolling.
- Verified editing the preset name and tag, Tab, arrow navigation, selecting Triangle and Square, changing speed, toggling Favorite and Show trail, playback and dragging Amplitude to 54%. The preview was returned to Moonrise.
- All 18 Rust tests passed. Release WebAssembly and offline module checks cover the JSON, text and choices. Both Clippy runs passed. Linux presented the components frame at 1280 × 1440. Physical phones, full desktop text entry, Windows and macOS were not exercised.

## Checkbox group and kitten

final result: passed

Compared the original and updated 1120 px and 390 px component scenes, plus the 300 px layout. Reviewed the [six-second close-up](proof/kitten.mp4) at frames 7, 66, 83, 92, 162 and 177. Fixed a visible neck seam during the jump and spaced the eyes farther from the mouth. The browser displayed the checkbox trail in dark mode and pet interaction in light mode. Verified the button and checkbox states and returned the preview to dark mode.

All 19 Rust tests, both Clippy checks, embedded WebAssembly tests and native Linux presentation passed. The kitten is opt-in. The pet action leaves the preset unchanged and the animation stops at rest. Windows, macOS and physical phones remain untested.

## Pixel alignment and checkbox cleanup

final result: passed

Compared the 1120 px and 390 px before and after renders with the 300 px editor and standalone keyboard. Working comparisons are in /tmp/forma-refine/compare.png and phone.png. Reviewed the [new animation](proof/kitten.gif) at frames 9, 24, 42 and 81. The browser showed a plain empty box on hover and both toggle states worked.

Fixed independent rounding of the sprite edges. At rest the two halves of the kitten's face now match pixel for pixel at 100%, 125%, 150%, 175%, 200% and 250% in the renderer tests. The tail and reaching paw retain their distinct poses. Small action icons use vector paths. Reviewed lake, slider and waveform spacing. All 21 Rust tests, native and WebAssembly Clippy, release module checks and the Linux presentation smoke test passed. Physical phone hardware, Windows and macOS remain untested.

## Shared pixel icon set

final result: passed

Compared the previous outlined glyphs with the pixel controls at 1120 px and 390 px, then reviewed the 300 px layout, standalone keyboard, catalog and lake controls. The [icon sheet](proof/icons.png) pairs enlarged and standard glyphs. The [component recording](proof/components.mp4) shows motion, menu selection and the kitten. Confirmed Favorite and the waveform menu in the local browser. Checkboxes keep their plain silhouette.

The shared renderer now moves control icons without changing the grid pitch during a press. Tests compare all 21 masks at three positions and six display scales, check reflection or rotation where appropriate and compare the two heart silhouettes. All 24 Rust tests, both Clippy checks, WebAssembly host checks and the native Linux smoke test passed. Phone sizes were rendered in software. Physical phones, macOS and Windows were not tested.

## Library expansion

final result: passed

Reviewed the 17 sections at phone and desktop sizes and the [tour](proof/library.mp4). Checked the [export panel](proof/export-panel.png) outside the catalog. Fixed a Reset hit target overlap at 300 px, a number field losing rapid arrow-key edits and the bottom sheet placement. The in-app browser showed a new tag after pressing Enter, preserved quick edits and moved focus into the sheet, between its two actions and back to the launcher on Escape.

The 29 Rust tests include all-section hit testing at seven widths from 300 to 1360, initial example activation and focus, search, calendar calculations and return to the preset editor. Release WebAssembly checks exercise all routes with reduced motion, field edits, month changes, modal focus and the offline module. Both Clippy runs and Linux native presentation passed. Physical phone hardware, assistive technology, macOS and Windows remain unverified. Larger application patterns use local data as described in LIBRARY.md.

## Optional glass preview

final result: passed

Compared the original and glass Selection screens at 1280 and 390 px and the standalone Keyboard at 390 px. Reviewed the dark popup and light editor, then fixed a shadow discontinuity at the popup midpoint. Checked frames of the [16-second tour](proof/glass.mp4) for selection, inputs, pickers and charts.

In the browser, Bounce stayed selected when pressing G twice. The release suite passed all 30 Rust tests, including a comparison of hit geometry and selection at both widths and pixel restoration when switching back. WebAssembly checks confirmed unchanged accessibility metadata and that the offline preview embeds the release module. Both Clippy runs and Linux native presentation passed. Physical phone performance of the CPU blur remains unmeasured.

## Liquid variant

final result: passed

Compared the two finishes at desktop and phone widths, including Selection, Keyboard, dark popup, and light editor. Reviewed a [synchronized keyboard recording](proof/liquid-comparison.mp4) with repeated pointer presses and preset changes. All six original Glass PNGs still match their saved versions byte for byte. The ambient accent in Liquid is more concentrated to reveal the lens on a dark background.

The browser opened in Liquid and L switched both ways. The standalone release tests verify the accessibility tree across style changes and both embedded builds. All 31 Rust tests passed including pointer movement, reduced motion and restoration. Clippy passed for both targets and the Linux host presented the Liquid frame. CPU cost on physical phones remains unmeasured.

## Liquid refraction and interactive catalog

final result: passed

Checked deeper refraction on Keyboard, Selection, the open menu and the volume fixture. Reviewed samples from the [18-second recording](proof/forma-highlights.mp4) for selection, dock, reference, menu, kitten, keyboard and mute. The contact animation preserves the original control areas. Motion tests check rest and reduced motion. All 100 Rust reference examples were compile-checked.

The browser loaded the site beneath /forma/ and exposed the host input, slider, mute switch and copy button in the accessibility tree. Tab entered the frame from the host, Right changed 68 to 69, Space muted to 0 and restored 69, and Tab left for the host button. A 15 ms tap focused Add a tag. Submitting glacé yielded its removable tag. The live Motion view switched to six labeled reference buttons and back. The temporary server is separate from the main preview.

Linux presented both the catalog and the volume fixture. See [measurements](PERFORMANCE.md) and [remaining platform checks](RELEASE.md). The host boundary tests inspect exported clipboard payloads and copy status without replacing a user's system clipboard. Desktop and browser composition paths have simulated event tests. No external publication took place.

## Focus timer

final result: passed

Compared the [desktop](proof/focus-1280.png), [short phone](proof/focus-375.png) and [tall preview](proof/focus-639.png) layouts and inspected the light theme, three landscapes and catalog entry. The first tall preview had a visible seam below the canvas. The corrected view uses the viewport height and centers the controls. Checked the refreshed 639 × 1309 browser panel. A 15 ms press started the timer. City stayed selected through a tick, Dunes preserved the paused time, and Reset restored the session. Dragging the slider from 25 to 36 updated the accessible duration and dial together.

Reviewed samples from the [13-second recording](proof/focus.mp4), generated by feeding timed pointer events to the shared Rust renderer. The release suite passed 50 tests, including a simulated late wake, interrupted scene changes, reduced motion and a check for rest between ticks. Clippy passed for both targets. The WASM checks passed and Linux presented a 1280 × 1440 frame. Physical phone behavior and other desktop hosts remain unverified for this example.

## Quiet hours and the shared time picker

final result: passed

Compared the [large layout](proof/quiet-1080.png), [phone](proof/quiet-390.png), [narrow phone](proof/quiet-300.png), [light theme](proof/quiet-light.png) and [Pickers](proof/quiet-catalog-1280.png) with the existing Liquid controls. I adjusted the bottom spacing, added a marker to selected weekdays and broke up the reflection into shorter ripples. Checked samples from the [11-second interaction recording](proof/quiet.mp4), including the sun blink and a rapid reversal.

The browser responded to a 15 ms tap on the moon, two-hour drag, typed 47, arrow increment, wheel gesture and Saturday toggle. Reset restored 22:30 to 07:00 on weekdays. Linux presented the view. Automated tests checked native keyboard entry, AccessKit spin buttons and the exported JSON in both builds without writing the system clipboard. All 56 Rust tests passed. Web checks, both Clippy targets, notices and local packaging passed. Physical touch devices, spoken screen readers and Windows and macOS runtime behavior remain unchecked.

## Command menu

final result: passed

Compared the [wide](proof/commands-1280.png), [390 px](proof/commands-390.png), [300 px](proof/commands-300.png) and [tall](proof/commands-639.png) layouts, the [light keyboard](proof/commands-light.png), [Quiet hours](proof/commands-night.png) and [single result](proof/commands-filter.png). Reviewed samples of a [12-second scripted interaction](proof/commands.mp4) from the Rust renderer. The field stays fixed as the menu shortens. The selected illustration settles and sleeps. The windowed list leaves space for navigation when the available height shrinks. Wheel movement stops at the endpoints.

In the live browser, Ctrl+K, arrow selection and Enter opened Quiet hours. Typing time picker opened the matching example. On the final build I verified the single result and sunrise, Esc and a 15 ms header tap that put focus into the search field. Release tests passed for all 61 cases, including command entry before the first redraw, reduced motion and a reversed selection. The Linux host presented 1280 × 1440. Both Clippy targets, the WASM suite, the library guide snippet, license notices and local archives passed. The standalone release contains the checked WASM and passed a module syntax check. The in-app browser blocks file URLs, so direct offline launch remains unverified. Physical phone, spoken screen reader, macOS and Windows runtime checks remain open.

## Accent mixer

final result: passed

Checked the [desktop](proof/accent-1280.png), [phone](proof/accent-390.png), [300 px](proof/accent-300.png), [tall panel](proof/accent-639.png), [light theme](proof/accent-light.png), [keyboard](proof/accent-keyboard.png) and [catalog](proof/accent-library.png) renderings. The tall layout uses extra space for the illustration. Reviewed samples of the [11-second interaction](proof/accent.mp4) generated from timed inputs to the Rust renderer. The wave follows a change of ink, while grip positions follow input directly.

In the live preview, a 15 ms tap on the bottle changed Iris to #FFB78F. A 15 ms tap focused the hex field. Replacing the selection with #7AE7D2 updated the live URL and a reload restored the value with hue 168°, saturation 69% and lightness 69%. Linux presented a frame with that seed. Tests covered neutral colors, sRGB round trips, tint contrast, fast input, malformed values, exact copy payload, reversal, rest, theme changes and reduced motion. The contrast ratio uses the theme paper. Real phone touch, spoken screen readers, direct offline file launch, system clipboard and Windows and macOS presentation remain unchecked for the mixer.

## Theme studio

final result: passed

Compared the [desktop](proof/theme-1280.png), [phone](proof/theme-390.png), [narrow](proof/theme-300.png), [tall panel](proof/theme-639.png), [light](proof/theme-light.png), [keyboard](proof/theme-keyboard.png) and [catalog](proof/theme-library.png) renderings. Reviewed samples of the [16-second walkthrough](proof/theme.mp4) from timed inputs to the shared renderer. The export fits at 390 × 844. Water keeps its phase during slider drags. Switching the lights on gives a single heart-shaped puff and the animation settles. Reduced motion skips the puff.

In the live browser I switched off the lights, dragged the slider to 23%, selected Fluid, visited the bottle, remixed Iris to #FFB78F and returned with the cabin settings intact. Reloading preserved Liquid, Fluid and the custom ink while resetting the preview. A separate Rust consumer compiled and ran the named dark and custom light exports. All 72 release tests passed. WebAssembly checks covered the clipboard payload and the offline module. Both Clippy targets, embedded JavaScript syntax, notices and package integrity passed. Linux presented 1280 × 1440. Direct file launch, physical mobile devices, system clipboard writes, spoken feedback and macOS and Windows presentation remain unchecked for this editor.

## Nightfall and application foundations

final result: passed

Compared [desktop](proof/nightfall-1280.png), [900 × 600](proof/nightfall-900.png), [phone](proof/nightfall-390.png), [300 px](proof/nightfall-300.png), [light](proof/nightfall-light.png) and [reset](proof/nightfall-dialog.png) renderings. Reviewed frames from the [15-second interaction](proof/nightfall.mp4). A light cat now reads against the dark roof and the desktop scroll edge fades when more layers are available.

In the served browser I changed reflections, switched density, enabled rain and saved. Reload restored the switches and percentages. The confirmation dialog exposed two buttons, Tab moved to the confirmation, and Escape returned focus to the opener. The Linux native host presented 1280 × 1440. All 81 release tests, both Clippy targets and the WebAssembly suite passed. Qt software checks exercised independent items, animated idle, wheel input, Tab handoff and shutdown at three scales. See [Qt limits](qt/README.md). Physical touch, direct file launch and Windows presentation remain unverified.

## Postcards

[Desktop](proof/postcards-1280.png) · [Compact desktop](proof/postcards-900.png) · [Phone](proof/postcards-390.png) · [Palette preview](proof/postcards-search.png) · [Motion](proof/postcards.mp4)

- Reviewed Rust renders at 300, 390, 639, 830, 900 and 1280 logical pixels. The desktop rail eases between widths, the grip tracks the pointer, and the 900 × 600 workspace fits without page scrolling. Narrow screens use tabs and stacked fields.
- In the live browser a 15 ms click focused New tag. Enter added “glow” and Ctrl+Z removed it. Filtering for “glac” selected Glacier and returned focus to Palette.
- Release tests cover drag grouping, history branching, overlay isolation, keypad shortcuts, invalid and oversized imports, export cancellation, changed drafts, integer scaling, reduced motion and return to idle. The WebAssembly check exercises the file bridge and compares the embedded offline module to the release binary.
- Linux native presentation was smoke tested. Full native dialog interaction, screen-reader use, physical phone input, macOS and Windows remain unverified. Qt integration stays separate.

## Reel

[Desktop](proof/reel-1280.png) · [Compact desktop](proof/reel-900.png) · [Phone](proof/reel-390.png) · [Clip grid](proof/reel-clips.png) · [Edited timeline](proof/reel-edits.png) · [Walkthrough with audio](proof/reel.mp4)

- Reviewed phone and desktop renders and sampled the 16-second recording. Center cropping preserves thumbnail proportions. The playhead skips the control rows on phones. At 900 × 600 the workspace fits without page scrolling. Bounds tests include 300 px and 1.25× scale.
- In the live browser, Space advanced playback. Dragging changed the in point to frame 48 and shifted Surf by 31 frames. Splitting, removing and undoing restored the second section. Zoom enabled the pan grip.
- All 103 workspace release tests passed. Coverage includes 30, 60 and 144 Hz clock ticks, omitted spans, one-frame limits, selection across pages, per-clip undo, mix offsets and a sample-by-sample comparison of the 16-bit WAV with the playback buffer. The WebAssembly suite checked the media bridge and embedded offline binary. Clippy passed for both targets.
- Linux presented a frame at 1280 × 1440. Physical audio latency and listening quality, native file dialogs, direct offline file launch, physical touch, Windows and macOS remain unverified. These generated scenes exercise UI behavior independently of video decoding, Qt and host applications.

## Design system

[Desktop](proof/system-1280.png) · [Phone](proof/system-390.png) · [Light](proof/system-light.png) · [Compact](proof/system-compact.png) · [16-second walkthrough](proof/system.mp4)

- Compared the receiver, [keyboard](proof/system-keyboard.png), [catalog](proof/system-library.png), [compact Reel](proof/system-reel.png), [light Reel at 900 × 600](proof/system-reel-light.png) and [cabin](proof/system-theme.png). Reviewed frames from the recording. The character has its own ledge and the mobile layout reserves scroll space for the bottom actions.
- In the live browser, 15 ms clicks scanned from 68 to 89 and selected Compact, Crisp, Frosted and Playful off. Reload and Theme navigation preserved those choices. Reset kept Liquid and restored the defaults. The Linux window presented 1280 × 1440.
- All 110 workspace release tests passed. Checks include fractional-scale layout bounds, text caret placement, selection, reduced motion, theme changes across views and equivalence of warm and cold glass renders. Status colors meet 4.5:1 against their opaque paper colors. This check covers the base palette only. The WebAssembly suite exercised settings and the embedded release. The generated compact configuration compiled against the local Rust library.
- Physical phone input, screen readers, direct offline file launch, Windows, macOS and Qt integration of the new settings remain unverified.

## Phase 5 regressions

The [visual test](studio/tests/visual.rs) drives real Rust pointer and action paths at fixed times. It checks four [reference frames](studio/tests/golden) captured before the cache changes. These cover a phone signal scan, a quick key release at fractional scale, the 2× Postcards scene and a compact Reel trim with a custom accent. Each image must retain its dimensions. At most 0.02% of channels can drift more than five levels to allow sparse rasterizer rounding differences across architectures.

Run `cargo test --locked --release -p forma-studio --test visual`. A failure writes the actual frame to the temporary directory. Inspect it against the reference before approving any intentional visual changes. Only the explicit command `cargo test --locked --release -p forma-studio --test visual refresh_visual_references -- --ignored` rewrites the PNGs.

The [Qt fixture](qt/README.md) checks immediate text entry, editing, composition and the window accessibility tree. The [profiling results](PERFORMANCE.md#phase-5-measurements) cover memory, render time and rest. In a browser the extracted site at `/forma/?reel&glass=liquid` advanced from frame 91 to 92, accepted a trim to frame 22 and restored frame zero on Undo.

## Design references

See the [carryover guide](docs/carryover/README.md) for refractive glass comparisons, motion traces, layout examples and proposed accessibility checks.
