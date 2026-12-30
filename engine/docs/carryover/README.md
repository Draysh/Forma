# Forma design and engineering references

These are the reusable findings from the retired desktop experiment. Rust owns the live components, design tokens and tests. The captures and data here are for review only. Use them to evaluate specific interactions before adopting any changes.

![Swatch showing the selected color and Copy hex action on a single refractive dock over the landscape](visuals/swatch-tablet.png)

## Suggested order

1. **[Refractive glass](materials.md)** — Try Swatch’s dock in the [accent mixer](../../studio/src/accent.rs). Refract the landscape beneath the controls. Keep the color sample exact, the text sharp and the rim continuous. Check for an extra inner outline on both bright and dark backgrounds.
2. **[Grouping and layout](components.md)** — Give related controls one surface. Separate subsections with headings and space. Reserve room for inline errors so the next action stays under the pointer.
3. **[Accessibility and input](accessibility.md)** — Verify keyboard reach, restored focus, text selection and reduced motion alongside every visual change. Reuse the regular icons in the Rust catalog. It already contains all 84 names from the experiment.
4. **[Application workflows](applications.md)** — Start with palettes and undo, then timer history, media selection and export estimates. Each proposal identifies Rust entry points and acceptance cases.

## Visual review pairs

| Compare | Look for |
| --- | --- |
| [Compact Swatch](visuals/swatch-compact.png) and [Luma](visuals/luma-tablet.png) | Keep the main artwork visible and the floating actions reachable as width changes. |
| [Clear](visuals/controls-clear-compact.png), [Liquid](visuals/controls-compact.png) and [Prism](visuals/controls-prism-compact.png) | Compare edge displacement and label contrast. Keep stronger color separation optional. |
| [Budget](visuals/controls-budget-compact.png), [over budget](visuals/controls-budget-error-compact.png) and [source error](visuals/studio-source-error-tablet.png) | Show the reason beside the relevant field and preserve a route to recovery. |
| [Keyboard focus](visuals/studio-hierarchy-focus-compact.png) and [high contrast](visuals/studio-hierarchy-contrast-compact.png) | Distinguish the focused control from the group without framing every row. |
| [Player](visuals/tempo-player-tablet.png) and [last clip](visuals/tempo-clips-end-tablet.png) | Check that the fixed transport leaves the final row reachable. |
| [Mixed-direction editing](visuals/folio-rtl-tablet.png) and [library search](visuals/cadence-search-compact.png) | Check caret direction, truncation and the selected item after filtering. |

## Motion and rendering checks

[Measurements](measurements.json) records the prototype’s colors, typography, two densities, shadows, optics and spring settings. Dimensions are logical pixels. Spring frequency is in Hz and damping is a ratio. Compare behavior at the same scale before transferring a value.

Watch the [single lens](visuals/controls.webp) and [grouped controls](visuals/studio-cluster.webp) in motion. These are scaled previews. For a repeatable comparison, replay [the pointer paths](drag.csv) at 120 Hz for two seconds. Map each normalized pair into the initial target rectangle. Press at center for the Controls lens (dock columns) or at the first sample for the Studio group (cluster columns). Advance one tick per row, capture the 48 marked frames and release at the end. Repeat with reduced motion and a drag beyond the target. Check for jumps on release and stale pixels around moving edges.

For a Rust performance comparison, use [the existing profiling procedure](../../PERFORMANCE.md). Include a moving backdrop under a stationary lens, then move the lens over a stationary backdrop. Damage must include both old and new bounds plus blur, displacement and shadow reach. Track glyph uploads and cache reuse separately from paint time. Compare incremental frames with a full repaint on the same renderer.

The earlier stress run used 60 warm-up frames and 3,600 measured frames at 900 × 660. A separate 720-frame run over 100,000 items peaked at 194 nodes. Reuse those workloads to check that retained work scales with visible rows. Establish Rust baselines independently using [Studio’s visual tests](../../studio/tests/visual.rs).
