# Accessibility and interaction tests for Rust Forma

These are proposed regression cases. Keep interaction rules in the Rust engine. The browser, winit and Qt hosts already handle platform integration. There is no need to maintain a separate Wayland client, font parser or accessibility bus implementation.

## P0 · Check reach alongside screenshot comparisons

Extend [Studio visual tests](../../studio/tests/visual.rs) with a small interaction snapshot captured after each settled render. Preserve the existing pixel tolerance and explicit golden update workflow. A correct image can still have an invisible hit target over a button.

1. From [Controls](../../src/controls.rs), record each hit in order with stable ID, role, enabled state, label, focus scope and visible logical rectangle. Apply the same scroll transform and viewport clipping as the host. Save ordered geometry separately from pixels so failures can name the control and frame. Reject duplicate IDs, empty accessible names and nonfinite bounds.
2. Count fully clipped tab stops separately and test that focusing them reveals them. For each visible, enabled keyboard target, check both dimensions against 24 logical pixels and route a pointer move to its visible center. Check `ui.hover` on a fresh instance with no held pointer. This exercises the actual reverse paint order, including disabled overlays. Report small targets and missed centers independently. Preserve stronger thresholds such as the 40-pixel command rows in [commands.rs](../../studio/tests/commands.rs).
3. Reproduce the compact defect at 410 × 710. A seven-pixel strip of the next selector still accepted input. At rest, fit the label and field together or leave both below the fold. Check normal and dense variants. During intentional scrolling, evaluate partially visible rows separately.
4. Trigger an inline validation error by crossing a numeric limit. Assert the stepper under the pointer stays at the same coordinates, the warning sits by its field, and click, Enter and the submit shortcut all respect the invalid state. Repeat after correction.

Use 390 × 844, 410 × 710, 1024 × 768, 1920 × 1080 and 2560 × 1440. Include one short landscape window. Vary device scale at 100, 125, 150, 175 and 200 percent independently of text zoom at 75, 100, 175 and 250 percent. Compare reduced motion, reduced transparency and high contrast where supported. Check actual ink in a large timer or heading at fractional scales. A prior rasterizer failure left correct metadata and empty glyphs. Inspect contrast over bright and dark artwork after compositing.

## P1 · Focus and host parity

[Overlays and ScrollArea](../../src/application.rs) already support restoring focus and revealing controls. Verify nested dialogs close one scope at a time, the underlying panel cannot receive activation, and a removed opener falls back to a visible sibling. Test Tab and Shift+Tab in both directions. Embedded `tab_within` must yield at the boundary. Reserve arrow keys for active sliders, text editors and list navigation before moving between controls.

Use the same action IDs and descriptions in [AccessKit](../../studio/src/accessibility.rs), [HTML](../../web/host.js) and [Qt](../../qt/forma_accessible.cpp). Keep filtered command identities stable across pages. Extend the existing web status behavior to short user-initiated changes such as “Text zoom 125 percent”. Emit once per change without moving focus or reading private content. On Linux, verify one polite AT-SPI Object Announcement event, then no duplicate on repaint. A registry event is separate from verifying actual spoken feedback.

Route touch contacts through the existing pointer cancellation path. Exercise a tap, drag beyond ten logical pixels, second finger, focus loss and lost capture. Cancel activation during scroll or pinch, retain the last contact position for an up without coordinates, and recheck the currently clipped target before activating.

## P1 · Typography

Reuse [Swash, bidi and grapheme shaping](../../src/shaping.rs). Expand [text shaping tests](../../tests/text_shaping.rs) with these fixtures and appropriate registered fallback fonts.

| Input | Assertion |
| --- | --- |
| `ÆØÅ`, `Cafe\u{301}`, `👩‍💻`, `🇩🇰` | Selection, delete, preedit cancel and commit preserve graphemes. Include Danish Ctrl plus, minus and zero bindings. |
| `น้ำ` and `นํ้า`, `ນ້ຳ` and `ນໍ້າ` | Compare advances and tone placement. The AM vowel's extra glyph must not create another logical caret stop. |
| `12 שלום (ABC)`, `لَا`, `ل‌ا` | Determine paragraph direction from the first strong letter, mirror punctuation where appropriate and preserve joining controls. |

Test wrapping, selection and pointer-to-caret round trips at each scale. Mirror rails, gutters and reading order independently of text shaping. Keep numbers and media time axes in their intended direction. Do not equate mirroring with translation.

Run the existing checks from `engine/` before expanding coverage.

```sh
cargo test -p forma-engine --test text_shaping --test application
cargo test -p forma-studio --test commands --test visual
```
