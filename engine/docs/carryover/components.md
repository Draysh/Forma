# Component and Studio handoff for Rust Forma

**Start with responsive form rows in the existing catalog.** They exercise the useful parts of the prototype through a small addition to the shared Rust engine. Keep control IDs, events, paint and hit registration in Rust across all hosts. These are porting notes and acceptance cases. They describe proposed changes unless explicitly listed as existing.

## Reuse the current engine

| Existing Rust building block | Useful addition |
| --- | --- |
| [Rect tracks](../../src/layout.rs), [Design](../../src/design.rs), [Canvas::width](../../src/paint.rs) | Measure before choosing a row or stack. Keep the existing proportional shrink behavior for callers explicitly asking for fixed tracks. |
| [SettingRow and compact menus](../../src/inspector.rs), [stepper and disclosure](../../src/collection.rs) | One trailing control column for all fields, a reserved description or error slot, one disclosure target and no hits for collapsed children. |
| [Controls](../../src/controls.rs), [Draft, ScrollArea, Overlays, Shortcut](../../src/application.rs) | Resolve enabled state before dispatching shortcuts. Reveal the focused control after reflow. Restore focus to a surviving trigger after popups close. |
| [CommandMenu](../../src/commands.rs), [TreeIndex](../../src/workspace.rs), [History and SplitPane](../../src/desktop.rs) | Share the same action IDs and enabled state across a measured toolbar, its overflow menu, and keyboard dispatch. Use the existing history and tree for editor transactions and layer navigation. |
| [Studio component example](../../studio/src/components.rs), [Designer](../../studio/src/designer.rs) | Add a responsive form example and a checked property editor alongside the existing theme preview and Rust configuration export. |

## Layout behavior to preserve

1. Measure the rendered text, real icons, gaps and minimum control sizes in logical pixels. Resolve inherited density, typography and spacing first. The prototype's spacing references were 4, 8, 12, 16 and 24. Map them onto the Rust design tokens. An explicit zero gap must survive inheritance.
2. Compare the total required width to the **allocated panel width**. Stack only when needed. Let a container override orientation, inset and gap below a local breakpoint. Start each layout from original constraints so widening restores the row. Preserve logical child order and stable IDs during both transitions.
3. Rewrap captions, descriptions and dynamic text using the available width after padding. Preserve deliberate blank lines. Remeasure height, reserve the scrollbar gutter if content overflows, and wrap again. Apply each narrow override at most once per pass through the tree. Bound retries and flag fixed-height text that still clips. The prototype supported one scrolling root and text leaves. Nested scrolling and button wrapping need their own tests.
4. For an action strip, measure every label before reserving More. When all actions fit, omit More. Otherwise reserve its width, keep the longest fitting prefix and preserve the remaining order in the menu. Translate contiguous Rust menu row IDs back to command IDs. Preserve the selected option if it moves into overflow.
5. Give repeated items stable keys scoped to their parent. A reorder keeps focus and local edits. Changing control kind at a key must reject old actions. On removal, release pointer capture, unsubscribe derived state and suppress hit testing immediately, even during an exit animation. Reorder and hide operations must affect whole subtrees.

### Regression fixtures

| Scenario | Expected behavior |
| --- | --- |
| A 900 px window contains a panel resized 360 → 240 → 360 px, with a 280 px breakpoint | Two 25 px labels start side by side with a 16 px gap. At 240 they stack with an 8 px gap and 4 px insets, totaling 66 px high. The original row returns at 360. |
| A 124 × 80 viewport contains two Danish paragraphs separated by a blank line | With an 8 px gutter, every shaped line fits 116 px. The blank line survives. Dragging past the bottom clamps to the maximum offset. Releasing outside clears capture. |
| A compact toolbar or short phone viewport leaves only 7 px of the next field visible | Adjust the flexible preview height so the label and target enter together at rest. Tab still reveals the entire target. Check dense and regular layouts at 410 × 710. |
| A form switches from valid to invalid and back | Keep a permanent status slot. A stepper stays at the same coordinate through repeated clicks. Gate the affected submit action, its keyboard shortcut and accessibility activation together. Save draft in a separate validation group stays available. |

**Reusable catalog example.** The clip-size calculator uses decimal kB = seconds × (125 × video Mbps + optional 16 for 128 kbps audio). For 30 seconds with audio, 5 Mbps yields 19.23 MB and 12 Mbps yields 45.48 MB. With a 25 MB limit, only the first permits copying. Compare unrounded kB against 1,000 × limit. Exclude container overhead explicitly. Use [ControlState](../../src/application.rs) carefully. Invalid remains editable, while Disabled gates submission. Exercise Ctrl+Enter alongside pointer input, large text and the two boundary values.

## State and work scheduling

Keep the simple Rust action model for ordinary screens. If a complex inspector needs dependency tracking, collect the signals actually read during evaluation. Replace obsolete dependencies when a branch changes. Restore outer tracking after nested evaluations, batch related writes and skip unchanged computed values. Test a diamond dependency updating once, a write during evaluation scheduling another pass, and a cycle preserving the last good value.

For replaceable background jobs such as filtered previews, keep one pending request per logical lane and issue a generation ticket on submission. A replacement invalidates pending and in-flight work. Accept a result only for the current uncancelled ticket, once. Keep progress monotonic below 100 until completion, close queues on shutdown and wake blocked workers. Use a separate ordered queue for saves that must all complete.

## Studio experiments worth retaining

The current Rust Designer already emits Rust configuration. A useful next increment would edit typed properties in the same model used for rendering and serialization. Keep edits data-only, with no execution of pasted source.

- Group the twelve editable properties into **Layer** (title, width, alignment, value), **Links** (binding, condition, compact width, accessible name) and **Theme** (gap, shine, finish, accent). The prototype allowed regular widths of 40–100%, compact widths of 0 for automatic or 40–100%, and gaps of 0–24 logical pixels.
- Start each keystroke from the pre-edit snapshot. Keep the last valid preview visible on an error and name the field immediately below the active section. Enter commits one undo step. Escape restores the original. Apply pasted blocks atomically, rejecting the entire block if one property fails. Prototype limits were 32 lines and 4 KiB per paste.
- Reusable instances shared titles and widths while keeping local position, value and binding. Link channels 1–255 synchronized values across screens. A visibility condition enabled a whole branch at 50 or above, or below 50 for the inverse. Keep hidden nodes selectable in the editor and omit them from preview input. Avoid linking the only visibility toggle inside the branch it hides.
- Share the preview and exported layout computation. If editable source export is added, replace only one uniquely identified project payload, reject missing or ambiguous markers, and preserve the surrounding bytes. Verify a no-change roundtrip with custom code around the payload. Keep this editor limited to the supported properties.

Place layout checks next to [layout.rs](../../src/layout.rs), scope and validation tests in [application.rs](../../tests/application.rs), and end-to-end catalog cases in [Studio tests](../../studio/tests). Compare browser and native output at phone and desktop sizes using the project's existing build workflow.
