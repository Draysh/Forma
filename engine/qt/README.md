# Forma inside Qt Quick

[FormaItem](forma_item.h) presents an independently owned Rust panel in a Qt Quick scene. The normal desktop and web builds do not depend on Qt. The item takes render and input callbacks. An optional bridge adds text editing and accessibility. The [test client](test/check.cpp) and [Rust panel](test/panel.rs) provide a complete minimal example using Forma’s existing volume, mute and text controls.

## Lifetime and input

- Construct the Rust state before the item and release it after the item is destroyed. Keep one set of controls, fonts, model and backing pixels per panel. The example uses a unique pointer with the Rust destructor.
- Render runs on the GUI thread with a physical width and height, device scale and elapsed seconds. Supply exactly that many tightly packed RGBA premultiplied pixels. Their storage must stay valid through the return and immediate copy. Return a null pointer to clear the frame. Only the owned snapshot goes to Qt paint.
- Begin and finish the Rust frame around drawing. Return the moving flag to request another tick. A single-shot timer stops when the scene settles. The default delay follows the current screen at 8–16 ms. Call `setAnimationInterval(milliseconds)` to override the delay, or pass zero to restore the default. This is a scheduling hint. Qt controls actual presentation.
- Send receives local logical pointer positions, wheel steps, focus and key events. A positive wheel step corresponds to one upward detent. Return false on unhandled input. Use Controls::tab_within to let Qt take over at the edges. Call Controls::cancel on blur. Handle a cancelled press separately from a release.
- The example maps 0–200 in integer percent. Its volume stays in memory. It never opens a device or changes system audio.
- A pointer press on an enabled slider gives it focus. Route the next `Step` to `Controls::step` with the focused ID. Arrows send one step, Home sends −100000 and End sends 100000 to select the limits. Text fields have first refusal on these keys. In a passive panel the native range owns focus, steps, bounds and drag cancellation.
- Keep one press per discrete action. Ignore synthetic auto-repeat releases and presses on Space, Return and keypad Enter. Allow arrow repeats on a focused range. Clear held keys on blur and keep shortcuts out of active text entry.

## Scheduling and fallback

For ordinary changes to application state, call `polish()` through a `FormaItem*`. The adapter records the request before calling the nonvirtual Qt method. Calling through a `QQuickItem*` bypasses this step. Qt combines repeated requests before the next scene sync. Panels without a text and accessibility bridge also combine layout changes. A pending layout is rendered before input so that hit testing sees current bounds. Panels with a bridge refresh their geometry immediately for input method and accessibility queries.

Use `redraw()` for an immediate snapshot. The built-in input and edit paths do this for handled events. When Qt owns the control and Forma supplies its appearance, disable the paint item's own input and preserve both changes to the pressed state, even for clicks shorter than one display interval.

```cpp
face->setAcceptedMouseButtons(Qt::NoButton);
face->setAcceptHoverEvents(false);
face->setActiveFocusOnTab(false);

// After changing the model read by the render callback
if (oldPressed != newPressed)
  face->redraw();
else
  face->polish();
```

An immediate redraw consumes the queued request. A later model change still schedules another frame. An unchanged pixel buffer skips the copy and paint request while still updating semantics and animation. The comparison uses the image bytes because matching model revisions can have different animation poses or backdrop samples.

Hiding an item, hiding or minimizing its window, or detaching it stops its animation timer and releases its CPU snapshot. The first frame on return uses zero elapsed seconds. The adapter assumes a shown Quick window during rendering.

### Measuring redraws

Read `FormaItem::windowStats(view)` on the GUI thread before and after a scenario. The counts cover all Forma items in that Quick window and reset with the window's lifetime.

- `renders` counts calls into the renderer. `unchanged` counts byte-identical results. `bytesCopied` counts the adapter's RGBA copies and `paintRequests` counts explicit calls to Qt's update method, including clears. Measure GPU uploads and presentation separately.
- `coalescedLayouts` counts layout changes folded into a pending layout. `skippedPolishes` counts scene callbacks with no remaining frame request. `timerTicks` counts animation timer wakeups.
- `snapshots`, `snapshotBytes` and `peakSnapshotBytes` measure live owned images and their high-water mark. One image per visible panel is the current output. Renderer material tiles, host backing buffers and scene graph textures have separate lifetimes and budgets.

Keep the native appearance visible until `setFrameStatus(callback)` reports a successful snapshot. The callback receives a boolean after each completed redraw, including identical frames. A null result, allocation failure or zero physical size clears the frame and reports false. Hidden or detached items with nonzero size skip drawing. Return null for unsupported content. The adapter can check pixel availability but cannot recognize an empty drawing or confirm on-screen presentation. Keep the paint item available to render the next frame, and update the native appearance only when the status changes. Clear the callback before destroying any object it references.

## Text and accessibility

Compile both `forma_item.cpp` and `forma_accessible.cpp`. Pass a live `QQmlEngine` to `setBridge` and keep the engine alive until the item is destroyed. The runtime needs the QtQuick QML module. Existing non-text panels can omit the bridge.

- **Describe** returns one snapshot per visible control in tab order after rendering. Use stable IDs and logical bounds from the current Rust hits. Copy strings and caret stops before calling Rust again. Supply the committed field text, anchor and caret in Unicode scalars, local caret x and the positions from `TextField::caret_stops`. The bridge converts between scalar indices and Qt UTF-16 offsets.
- **Apply** routes operations to the Rust model. Focus, trigger and set-value handle buttons, toggles and sliders. Select and replace use scalar boundaries. Mark carries temporary composition and a cursor within it. Jump and erase delegate grapheme movement and deletion to the shared field. Return true to redraw after a change. Cancel composition on blur and when the focused field disappears.
- **Input methods** can query the selection, surrounding text, positions and cursor rectangle. A press immediately places the caret. The item supports drag selection, navigation with Shift, cut, copy, paste, select all, commit, replacement and cancellation in single-line fields.
- **Accessibility** uses empty Quick items to place controls under the window in Qt’s accessibility tree. Custom Qt interfaces expose names, state, geometry, focus, actions, values and editable text. Rust retains the only widget model and paints all visible content. The example maps Volume, Mute and Clip name. Map additional application roles explicitly when extending it.

For compact panels, fill in `Control.description`, `validation`, `selected`, `expanded` and slider `increment` as appropriate. The bridge exposes combo boxes, radio buttons, list items and menu actions. Use `editingText()` to guard editor shortcuts. Call `setVerticalSteps(false)` when the parent editor owns Up and Down.

### Fractional ranges

Keep `minimum`, `maximum`, `value`, `increment` and the `SetValue` callback in integer ticks. Set `ticksPerUnit` to the number of ticks per displayed unit. For a playhead measured in hundredths of a second, set `ticksPerUnit = 100`, `increment = 1` and `pageSteps = 25`. An accessible write of 1.25 seconds arrives as 125 ticks. Refresh `valueText` with the spoken value after each edit. Leave it empty for a numeric reading.

Arrows send one increment through `Step`. Page Up and Page Down send a signed count of increments. The default is ten. Set `pageSteps = 0` to let a parent handle paging. Home and End send −100000 and 100000 to request the endpoints. Keep text navigation in the editor. Rebuild Qt consumers alongside the adapter when updating the appended control fields.

## Check

Run `qt/check.sh` from the engine directory on Linux with Qt 6 Quick and Test development headers, the QtQuick QML runtime, pkg-config, a C++20 compiler and Rust. On Ubuntu install `qt6-declarative-dev`, `qml6-module-qtquick` and `qml6-module-qtqml-workerscript`. The private fixture under `target/qt-host` uses an offscreen platform, software rendering and its own clipboard.

At 1×, 1.25× and 2× the test drives two independent panels, verifies idle, changes scale-dependent geometry, adds a text field and removes it. It checks click-to-type, a composed accent, a supplementary character, backward selection, clipboard, replacement, focus and actions through the window accessibility tree. A separate panel checks resize coalescing, press and release between frames, owned snapshots, hidden and resumed animation, and invalid frames. Real IME candidate windows, spoken announcements, native Windows Qt, live video compositing and the system clipboard still need testing in a desktop session.

The demand fixture exercises 100 resize and press cycles, verifies both edges, changes windows and checks snapshot release on teardown. To observe two settled panels for a full minute, run the compiled fixture directly after `qt/check.sh`. This includes a two-second settling period before the idle measurement.

```sh
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software QT_NO_GLIB=1 \
QT_IM_MODULE=compose QT_QPA_PLATFORMTHEME=generic QT_SCALE_FACTOR=1 \
FORMA_QT_IDLE_CHECK=1 timeout 80s target/qt-host/check
```
