# A shared glass surface for Rust Forma

**Start with one opt-in artwork dock.** Put the selected color, editable value and Copy button on a single refracting sheet over the palette artwork. Keep ordinary settings on a quieter surface. This preserves the most distinctive visual result of the experiment without changing the existing keyboard, recessed wells or controls by default.

## Composition rules worth keeping

| Context | Treatment |
| --- | --- |
| Section, group, form | Transparent layout with heading, spacing and clipping. Never draw a border just because a group exists. |
| Card, inspector | One solid card or frosted inspector at the outer level. Descendants inherit the painted surface, including across transparent intermediates. Use a divider and smaller heading for Audio inside Focus session. |
| Toolbar | One shared liquid background with 4 logical pixels of padding. Keep children clear and reserve a 40-pixel More action for commands that overflow. Preserve the active preset on compact screens. |
| Floating controls over artwork | Explicit refractive overlay. Composite the backdrop first, the lens second, then text, icons and focus. Reserve space for the transport when covering scrollable rows. |

Track painted depth along each ancestor path. Flag a third painted panel for review. Control faces and keyboard focus rings are separate. Preserve the existing [Rust typography, spacing and density settings](../../src/design.rs). The study's hierarchy used headings of 22, 17 and 15 logical pixels and spacing steps of 4, 8, 12, 16 and 24.

The Swatch reference centered its dock at the bottom of the artwork. Width was the lesser of the available width and 38% of it clamped to 620–744. Allow a 12-pixel halo on compact screens and 20 elsewhere around a 70-pixel content band. The glint followed selection across five colors from 0 to 1. This was a custom refractive dock, distinct from the adjustable Prism test lens.

## Optical recipe

[The Rust material pass](../../src/glass.rs) already provides inward bending, a sampled frost grid, adaptive contrast, pointer lighting, an interior fast path and bounded tile caching. Prototype the following differences in `Lens` and `Face::paint`, keeping the existing `Optics` settings intact. The experimental Clear name denotes a thin lens. Rust's existing Clear already changes opacity, blur and bend, so multiplying both sets of gains would overdrive it.

| Reference | Thickness t | Spectral split | Tint density multiplier |
| --- | ---: | ---: | ---: |
| Clear | 0.28 | 0 | 0.42 |
| Liquid | 0.75 | 0.018 × t | 0.72 + 0.24 × t |
| Prism | 1.00 | 0.11 × t | 0.72 + 0.24 × t |

1. Clamp finite thickness to [0, 1], falling back to the preset on invalid input. Weight is `0.56 + 0.92t`. Let s be half the smaller visible lens dimension, excluding the 3-pixel shadow. Limit inward displacement to `min(0.85s, 14.5 × weight)` and falloff width to `min(s, 20 × weight)`. The reference corner radius was `min(22, 0.53s)`. Retain host geometry for existing controls.
2. With positive inward distance d, set `e = clamp(1 − d / falloff, 0, 1)`. The inward ray follows the negative outward normal. Multiply displacement by `e² × (0.62 + 0.38e + 0.46 × clamp((s − 22)/60, 0, 1) × (1 − e))`. The middle needs no extra samples. Scale logical coordinates to physical pixels once.
3. At rest use inward distances multiplied by `1 + split`, `1` and `1 − split` for red, green and blue. Sample bilinearly and clamp at crop boundaries. A neutral outward ray at `8 × weight × e` gives a backdrop reflection. Blend its color with weight `e⁵ × (0.13 + 0.15 × hotspot) × weight` where the highlight ranges from 0 to 1.
4. Keep a single monotonic lip. The reference used smoothstep over the outer 1.65 pixels. In Rust, inspect the existing `4 × bend × (1 − bend)` caustic separately on a flat backdrop. Its interior peak can form a second concentric line. For the new profile, compare a monotonic falloff before adding any stroke.
5. For a held lens, spring the press amount from 0 to 1 with frequency 6 Hz and damping ratio 0.84. Multiply width by `1 + 0.07 × press`, divide height by the same factor and add up to 0.12 to thickness. Preserve the hit rectangle. Keep dragging direct, settle on release, and suppress deformation with reduced motion.

For connected controls, use one union before lighting. For negative-inside distances a and b and blend radius k > 0, set `w = 4k/3`, `h = clamp(1 − |a − b|/w, 0, 1)`, and `distance = min(a, b) − w × h³ × (4 − h)/16`. Interpolate the normals using smoothstep of `clamp(0.5 + (a − b)/(2w), 0, 1)`. This preserves a maximum bridge depth of k/4. Use the hard minimum at zero radius. Keep actions and focus distinct as the shapes meet.

## Integration and acceptance

- Use [HostMaterial and Backdrop](../../src/glass/host.rs) with a static, explicit snapshot. Keep the opaque default, reduced-transparency override and invalid-crop fallback. Preserve [palette contrast and focus tokens](../../src/tokens.rs). Use a known backing for variable artwork behind labels.
- Include profile and thickness in cache identity. If adding sharper source samples beyond the frost grid, validate the actual extra samples too or skip caching that pass. A changed image can have the same averaged grid. Leave moving glints and deformation uncached.
- Extend [backdrop tests](../../tests/backdrop.rs) with flat gray, a hard color boundary, fine stripes and a detailed shoreline at 1×, 1.25×, 1.5× and 1.75×. Check for a second line, dark corner seams, chromatic streaks and crop bleed. Keep fine high-contrast detail in the tests even if the showcase looks better with the rim over water.
- Compare compact 410 × 710, tablet 1024 × 768 and desktop 1920 × 1080 and 2560 × 1440. Check 250% text, dense mode, reduced motion and opaque mode independently. Ensure a partially visible next selector cannot leave only a few clickable pixels. Keep labels and fields together and reveal them on keyboard focus.
- From the engine directory run `cargo test -p forma-engine --test backdrop` and `cargo test -p forma-engine --lib glass`. Review the standalone Keyboard and catalog on native and browser targets before changing a default.
