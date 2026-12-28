# Forma inside Qt Quick

[FormaItem](forma_item.h) presents an independently owned Rust panel in a Qt Quick scene. The normal desktop and web builds do not depend on Qt. The item takes render and input callbacks. An optional bridge adds text editing and accessibility. The [test client](test/check.cpp) and [Rust panel](test/panel.rs) provide a complete minimal example using Forma’s existing volume, mute and text controls.

## Lifetime and input

- Construct the Rust state before the item and release it after the item is destroyed. Keep one set of controls, fonts, model and backing pixels per panel. The example uses a unique pointer with the Rust destructor.
- Render runs on the GUI thread with a physical width and height, device scale and elapsed seconds. Supply exactly that many tightly packed RGBA premultiplied pixels. Their storage must stay valid through the return and immediate copy. Return a null pointer to clear the frame. Only the owned snapshot goes to Qt paint.
- Begin and finish the Rust frame around drawing. Return the moving flag to request another tick. A single-shot timer stops when the scene settles. Call redraw when application state changes outside an input event.
- Send receives local logical pointer positions, wheel steps, focus and key events. A positive wheel step corresponds to one upward detent. Return false on unhandled input. Use Controls::tab_within to let Qt take over at the edges. Call Controls::cancel on blur. Handle a cancelled press separately from a release.
- The example maps 0–200 in integer percent. Its volume stays in memory. It never opens a device or changes system audio.

## Text and accessibility

Compile both `forma_item.cpp` and `forma_accessible.cpp`. Pass a live `QQmlEngine` to `setBridge` and keep the engine alive until the item is destroyed. The runtime needs the QtQuick QML module. Existing non-text panels can omit the bridge.

- **Describe** returns one snapshot per visible control in tab order after rendering. Use stable IDs and logical bounds from the current Rust hits. Copy strings and caret stops before calling Rust again. Supply the committed field text, anchor and caret in Unicode scalars, local caret x and the positions from `TextField::caret_stops`. The bridge converts between scalar indices and Qt UTF-16 offsets.
- **Apply** routes operations to the Rust model. Focus, trigger and set-value handle buttons, toggles and integer sliders. Select and replace use scalar boundaries. Mark carries temporary composition and a cursor within it. Jump and erase delegate grapheme movement and deletion to the shared field. Return true to redraw after a change. Cancel composition on blur and when the focused field disappears.
- **Input methods** can query the selection, surrounding text, positions and cursor rectangle. A press immediately places the caret. The item supports drag selection, navigation with Shift, cut, copy, paste, select all, commit, replacement and cancellation in single-line fields.
- **Accessibility** uses empty Quick items to place controls under the window in Qt’s accessibility tree. Custom Qt interfaces expose names, state, geometry, focus, actions, values and editable text. Rust retains the only widget model and paints all visible content. The example maps Volume, Mute and Clip name. Map additional application roles explicitly when extending it.

For compact panels, fill in `Control.description`, `validation`, `selected`, `expanded` and slider `increment` as appropriate. The bridge exposes combo boxes, radio buttons, list items and menu actions. Use `editingText()` to guard editor shortcuts. Call `setVerticalSteps(false)` when the parent editor owns Up and Down.

## Check

Run `qt/check.sh` from the engine directory on Linux with Qt 6 Quick and Test development headers, the QtQuick QML runtime, pkg-config, a C++20 compiler and Rust. On Ubuntu install `qt6-declarative-dev`, `qml6-module-qtquick` and `qml6-module-qtqml-workerscript`. The private fixture under `target/qt-host` uses an offscreen platform, software rendering and its own clipboard.

At 1×, 1.25× and 2× the test drives two independent panels, verifies idle, changes scale-dependent geometry, adds a text field and removes it. It checks click-to-type, a composed accent, a supplementary character, backward selection, clipboard, replacement, focus and actions through the window accessibility tree. Real IME candidate windows, spoken announcements, native Windows Qt, live video compositing and the system clipboard still need testing in a desktop session.
