# Moonrise
## Vampiric Vogue

### Creative brief

Design Moonrise like a gothic fashion magazine with the poise and menace of Mina from Deadlock. I want the confidence of someone who can command a room with a glance. At rest, leave room for the eye to linger. On interaction, let it bite.

Give each composition a clear star. Use dramatic type, deep ink, warm ivory and a deliberate flash of crimson. Let the display face set the editorial tone. Use framing, scale and timing to give the controls presence. The family should still feel unmistakably Moonrise when the headline is gone and the accent changes.

Keep related controls close. Let icons give them character and make their purpose easy to recognize. Let motion build anticipation, strike decisively and come to a precise rest. Make space for a beautiful visual effect purely for the pleasure of seeing it. Choose the moment, direct the eye and leave the result clear.

### How this translates to controls

**Minimalism means a clear hierarchy.** Keep the cues that help people find, understand and enjoy an action. Group by intent with spacing, alignment, headings and, when useful, a shared surface. The strongest contrast belongs to the most important action within each group. Use a display face for a focal point and a steady reading face for everyday labels.

**The vampiric quality comes from composure and timing.** Picture the instant the subject of a fashion portrait turns their eyes to the camera. The frame holds still. One purposeful change takes all the attention. Give a selection that same certainty by bringing the chosen option into focus immediately, then letting the light settle. Keep its neighbors still.

**Keep the control shapes clear.** Use even strokes and compact, complete checkmarks. Avoid pen flourishes, handwriting animations, ornamental underlines and feather motifs. Use a change of weight for tabs and a change of surface for grouped settings. A histogram can emphasize the selected bar itself. Choose the simplest geometry that makes each control readable and easy to use.

**Icons convey purpose.** Design the family at actual size, with a consistent optical weight, baseline and approach to filled and outlined states. Pair unfamiliar symbols with visible labels. A waveform selector can show the chosen shape next to its name. An empty heart and a filled heart should mean the same thing on every screen.

**Effects are welcome.** A passing reflection, an ink bloom, a dramatic reveal or a moment of stillness can be as expressive as a title. Let the effect grow out of the control itself. A switch can pull a glossy tide of color behind the thumb, while a waveform can open out of a single luminous thread. Multiple details can move together when they direct the eye to the same event. Keep the text readable and allow a quiet finish. Save the most theatrical gestures for a first reveal, a significant confirmation or the arrival of awaited content. Frequent actions should still feel good on the hundredth use.

### Motion direction

Use these as examples, with timing tuned to the action. A quick attack and a slower recovery can carry more emotion than distance alone. Keep springs interruptible and input targets stable.

| Moment | Desired feeling | One way to get there |
| --- | --- | --- |
| Approach | Invitation | Let light gather along the edge nearest the pointer. |
| Press | Tension | Compress briefly while the label holds its baseline. |
| Commit | Authority | Give the decisive change a sharp onset. Let a glint travel through the new mark and die away. |
| Selection | Intent | Let the selected option catch the light while the old one recedes. Keep labels fixed. |
| Waiting | Suspense | In a preset preview, let a thread of light trace a wave. When data arrives, open it into the actual waveform in one clean sweep. Keep status text visible. |
| Recovery | Composure | Settle completely. A cancelled action returns quietly. A successful one leaves the new state legible. |

For a known duration, show measured progress. An indeterminate effect must never imply a measured percentage. Provide a clear reduced-motion state with the same information. The preset and waveform examples are studies awaiting design approval. Keep cancellation available during the wait and reserve Replay for a finished run.

### Review before showing the work

1. **Recognition.** Hide the masthead and swap crimson for another accent. Which details still identify Moonrise? If the answer is only the heading or color, revisit the controls.
2. **Hierarchy.** At a glance, where does the eye go first? Can someone find the controls for one task together on a phone and desktop? Can they tell what each icon means before and after selection?
3. **Emotion.** Watch at normal speed and name the moment that feels commanding, seductive or surprising. Then freeze the frame at its most dramatic point. Are labels and states still clear?
4. **Resolution.** Watch through the ending. Is waiting distinguishable from idle, success and cancellation? Can someone who missed the animation still read the outcome?
5. **Interaction.** Reverse direction, release outside, check keyboard focus and touch, then repeat with reduced motion. Check the shared Rust control on native and browser builds.

Use the independent review process in `AGENTS.md`. Score what the captured work actually shows. Record the user's explicit likes and dislikes separately from the panel's preferences. Run `./record-moonrise-library.sh --nocturne` from `engine` to capture the preset editor, selection, actions, switch and both loading demos through completion. Use `--selection` to check the editor, confirmations, tabs, segmented control and histogram, or `--vogue` for the broader tour.

### Couture preset controls

The preferred study is the left column of the Atelier comparison. Keep the moderately emphasized selected word, italic numerals, quiet captions, square Save face and crimson confirmation sweep together in the preset editor. Use the approved rounded switch for binary settings. It leaves the largest solid area for Save and echoes the slider thumb. The preference for square corners applies specifically to Save.

The shared Rust controls are opt-in. See `studio/examples/couture.rs` for the working panel and how to bind `Controls::couture_modes`, `couture_intensity`, `couture_switch` and `couture_save`. Give each control a stable ID and reserve one ID per mode. Enable the full presentation and Moonrise focus contours with `ui.set_couture(true)`. The host confirms a successful write before changing the Save state, then clears it when the values change. Use `finish_with_focus` to distinguish keyboard focus from pointer capture.

To record this panel, run `cargo run --release -p forma-studio --example couture -- --film` from the engine directory. Standard output is raw RGBA at 800 × 1160 and 60 frames per second. The native tour simulates successful storage. The standalone browser example stores the three preset values in local storage.

### Couture library

The desktop `--library` and `--moonrise-library` flags and the browser `?library` and `?moonrise-library` routes open Couture. Use `--classic-library` or `?classic-library` for the original catalog.

Use `Studio::show_couture_library(section)` for the integrated editor and catalog, or call `ui.set_couture(true)` before drawing your own controls. This also enables Moonrise. Call `ui.set_couture(false)` to return to the Moonrise presentation. Existing apps opt in explicitly.

Use the display face selectively. Size selected modes by a shared 20 px capital height and tabs by 16.5 px, fitting down for smaller targets. Let descenders extend below the common baseline. Use sans for radio cards, ordinary inputs, dropdowns, document tabs, navigation steps and pagination. Round field corners and leave the switch rail borderless at rest. Preserve the keyboard focus indicator.

Keep related labels and switches together. Give primary actions the square ivory surface and an icon matching the operation. Reserve their crimson sweep for confirmation. Secondary buttons keep their pressure response so a loading state or changing number can hold attention. Use the same round handle on continuous and discrete scales, retaining meaningful stops and measurement marks. Keep units and explanations legible when the selected value changes.

Run `./record-moonrise-library.sh --collection` for the scripted 60 fps editor and component tour. The Copy demonstration simulates clipboard acknowledgement. The standalone build generates `Moonrise Couture Library.html` for interactive review.

### Histogram sliders

Run `./record-histograms.sh` to generate the interactive offline comparison and 60 fps film. The three studies use the same 16 bins and pointer input. Set `ui.histogram_style` to `HistogramStyle::Column` for discrete bars, `HistogramStyle::Silk` for a continuous area through sample values or `HistogramStyle::Pearls` for linked points. All three expose the same discrete values. Moonrise uses Silk by default. The pearl stays on the selected sample while the reflection follows the gesture. Use `HistogramStyle::Classic` to restore the earlier bar treatment. Regular sliders are independent.
