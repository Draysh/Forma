use super::*;
impl Library {
    fn stride(small: bool, n: usize) -> f32 {
        match (small, n == 4) {
            (true, true) => 286.,
            (false, true) => 322.,
            (true, false) => 180.,
            _ => 216.,
        }
    }
    pub(crate) fn example_top(&self, small: bool, i: usize) -> f32 {
        let stride = Self::stride(small, self.groups[self.section].len());
        if small {
            253. + i as f32 * stride
        } else {
            268. + (i / 2) as f32 * stride
        }
    }
    pub fn height(&self, w: f32) -> f32 {
        if w < 960. {
            if self.browsing {
                1010.
            } else if self.section == 4 {
                1420.
            } else {
                1370.
            }
        } else {
            984.
        }
    }
    fn index(&mut self, ui: &mut Controls, p: &mut Canvas, r: Rect) {
        let t = ui.theme;
        ui.text_input(
            p,
            SEARCH,
            rect(r.x, r.y, r.w, 44.),
            Item::new("Find a control", Glyph::Search),
            &mut self.search,
            false,
        );
        let term = self.search.value().trim().to_lowercase();
        let mut y = r.y + 59.;
        let stride = (t.design.row() - 1.).min((r.h - 99.) / GROUPS.len() as f32);
        if !self.search.value().is_empty() {
            let a = rect(r.x, y, r.w, 36.);
            ui.register(CLEAR, a, "Clear search", Role::Button);
            p.text("Clear search", a.x + 12., a.cy(), 15., Label, t.accent);
            y += 40.;
        }
        let mut found = false;
        for (i, &(title, icon, demos)) in GROUPS.iter().enumerate() {
            let matched = demos.iter().find(|d| d.matches(&term));
            let exact = title.to_lowercase().contains(&term);
            if !exact && matched.is_none() {
                continue;
            }
            found = true;
            let name = if exact {
                title
            } else {
                matched.unwrap().title()
            };
            let a = rect(r.x, y, r.w, stride - 3.);
            let id = NAV + i as Id;
            let on = i == self.section;
            ui.register(id, a, name, Role::Choice(on));
            let f = ui.animate(id, 2, on as u8 as f32, ui.feel.glide);
            let h = ui.hover_amount(id);
            let face = mix(t.paper, t.well, f + 0.6 * h);
            if !t.glass || h + f > 0.03 {
                p.surface(a, t.design.radius(11.), face, t, Layer::Button);
            }
            let c = mix(t.secondary, t.ink, f + h);
            ui.animated_glyph(
                p,
                id,
                icon,
                a.x + 21.,
                a.cy() - 2. * h,
                16.,
                mix(c, t.accent, f),
            );
            let size = t.design.label();
            let size = size.min(size * (a.w - 53.) / p.width(name, size, Label).max(1.));
            p.text(name, a.x + 42., a.cy(), size, Label, c);
            y += stride;
        }
        if !found {
            p.text("No matches", r.x + 12., y + 18., 16., Body, t.secondary);
        }
    }
    pub fn paint(
        &mut self,
        p: &mut Canvas,
        ui: &mut Controls,
        l: Layout,
        notice: Option<(Id, bool, f32)>,
    ) {
        if ui.moonrise() {
            self.moon_paint(p, ui, l, notice);
            return;
        }
        let t = ui.theme;
        let small = l.mobile;
        let x = if small { l.left } else { l.left + 268. };
        let w = l.left + l.inner - x;
        if small {
            let a = rect(x, 82., 124., 40.);
            ui.register(BROWSE, a, "Browse sections", Role::Button);
            p.glyph(Glyph::GridFilled, x + 10., a.cy(), 16., t.accent);
            p.text(
                if self.browsing { "Close" } else { "Browse" },
                x + 28.,
                a.cy(),
                16.,
                Label,
                t.secondary,
            );
            if self.browsing {
                self.index(ui, p, rect(x, 141., w, 800.));
                return;
            }
        } else {
            self.index(ui, p, rect(l.left, 108., 209., 822.));
        }
        let a = rect(x + w - 120., if small { 82. } else { 901. }, 120., 40.);
        ui.register(EDITOR, a, "Preset editor", Role::Button);
        p.center(
            "Preset editor",
            a,
            16.,
            Label,
            mix(t.secondary, t.accent, ui.hover_amount(EDITOR)),
        );
        let title = GROUPS[self.section].0;
        let size = if small { 36. } else { 52. };
        let y = if small { 174. } else { 147. };
        let right = p.text(title, x - 1., y, size, Display, t.ink);
        p.round(
            rect(
                right + size * 0.13,
                y + size * 0.19,
                size * 0.16,
                size * 0.16,
            ),
            size * 0.08,
            t.accent,
        );
        let start = right + size * 0.68;
        let scene = rect(
            start,
            y - 51.,
            x + w - start,
            if small { 81. } else { 102. },
        );
        if scene.w > 66. {
            ridge(
                p,
                scene,
                t,
                self.section,
                if ui.reduced { 1. } else { self.age },
            )
        }
        let toggle = rect(x, if small { 194. } else { 181. }, 118., 38.);
        let (label, icon) = if self.reference {
            ("Examples", Play)
        } else {
            ("Reference", Glyph::Diamond)
        };
        ui.register(REFERENCE, toggle, label, Role::Button);
        let over = ui.hover_amount(REFERENCE);
        ui.animated_glyph(
            p,
            REFERENCE,
            icon,
            x + 10.,
            toggle.cy() - over * 2.,
            18.,
            t.accent,
        );
        p.text(
            label,
            x + 26.,
            toggle.cy(),
            16.,
            Label,
            mix(t.secondary, t.ink, over),
        );
        if self.reference {
            p.text(
                "Tap to copy Rust",
                x + 126.,
                toggle.cy(),
                14.,
                Body,
                t.secondary,
            );
        } else if matches!(self.section, 10 | 11 | 13 | 14 | 15) {
            p.text(
                "Local sample data",
                x + 126.,
                toggle.cy(),
                14.,
                Body,
                t.secondary,
            );
        }
        let n = self.groups[self.section].len();
        let width = if small { w } else { (w - 56.) / 2. };
        let stride = Self::stride(small, n);
        let base = self.base();
        for (i, example) in self.groups[self.section].iter_mut().enumerate() {
            let col = if small { 0 } else { i % 2 };
            let row = if small { i } else { i / 2 };
            let id = base + i as Id * 100;
            let age = ((self.age - 0.024 * i as f32) / 0.28).clamp(0., 1.);
            let dy = if ui.reduced {
                0.
            } else {
                (1. - age).powi(3) * 9.
            };
            let left = x + col as f32 * (width + 56.);
            let top = if small { 253. } else { 268. } + row as f32 * stride;
            p.text(
                example.kind.title(),
                left,
                top + dy,
                t.design.size(if small { 21. } else { 23. }),
                Display,
                if self.spotlight == Some(i) {
                    t.accent
                } else {
                    t.ink
                },
            );
            let area = rect(left, top + 32., width, stride - 72.);
            if self.reference {
                example.kind.recipe().paint(
                    ui,
                    p,
                    RECIPE + i as Id,
                    area,
                    example.kind.title(),
                    notice,
                )
            } else {
                example.paint(ui, p, id, area, notice)
            }
        }
        let next = GROUPS[(self.section + 1) % COUNT].0;
        let b = rect(
            x,
            if small { l.height - 61. } else { 901. },
            (w - 106.).min(196.),
            40.,
        );
        ui.register(NEXT, b, &format!("Next section, {next}"), Role::Button);
        let c = mix(t.secondary, t.accent, ui.hover_amount(NEXT));
        let title = format!("Next   {next}");
        let size = 16. * ((b.w - 21.) / p.width(&title, 16., Label)).min(1.);
        let end = p.text(&title, b.x, b.cy(), size, Label, c);
        p.glyph(Glyph::Right, end + 12., b.cy(), 16., c);
        let focus = rect(
            if small {
                x + w - 102.
            } else {
                x + (w - 102.) * 0.5
            },
            b.y,
            102.,
            b.h,
        );
        ui.register(crate::id::FOCUS, focus, "Focus timer", Role::Button);
        let c = mix(t.secondary, t.accent, ui.hover_amount(crate::id::FOCUS));
        p.glyph(Glyph::Clock, focus.x + 9., b.cy(), 16., c);
        p.text("Focus timer", focus.x + 24., b.cy(), 15., Label, c);
        self.paint_overlay(p, ui, l);
    }
    pub(crate) fn preview(
        &mut self,
        p: &mut Canvas,
        ui: &mut Controls,
        l: Layout,
        i: usize,
        notice: Option<(Id, bool, f32)>,
    ) {
        let base = self.base();
        let examples = &mut self.groups[self.section];
        if let Some(example) = examples.get_mut(i) {
            let h = match example.kind {
                // Intensity paints a 100px control 9px above the sample origin.
                Slider if ui.couture() => 82.,
                Buttons | Reactions if ui.couture() => 50.,
                Code if ui.couture() => 94.,
                Date | Range | Time => 220.,
                Palette => 136.,
                Keys => 86.,
                Name | Code => 50.,
                _ => 112.,
            };
            let id = base + i as Id * 100;
            let mut area = rect(l.left, (l.height - h) * 0.5, l.inner, h);
            // The page supplies the title. Keep the live value in the tile
            // when the catalog caption is absent. Intensity draws its own.
            if ui.couture() && example.kind != Slider {
                if let Some(value) = example.scale_readout() {
                    let histogram = example.kind == Histogram;
                    let top = (l.height - if histogram { 132. } else { 92. }) * 0.5;
                    let w = p.couture_width(&value, 26.).min(l.inner);
                    p.couture_text(
                        rect(area.right() - w, top, w, 26.),
                        &value,
                        if ui.dragging(id) {
                            ui.theme.accent
                        } else {
                            ui.theme.ink
                        },
                    );
                    area.y = top + if histogram { 41. } else { 20. };
                }
            }
            example.paint(ui, p, id, area, notice);
            self.paint_overlay(p, ui, l);
        }
    }
    pub(super) fn paint_overlay(&mut self, p: &mut Canvas, ui: &mut Controls, l: Layout) {
        let t = ui.theme;
        let reveal = ui
            .animate(
                self.base(),
                50,
                self.overlay.is_some() as u8 as f32,
                Spring::new(480., 37.),
            )
            .clamp(0., 1.);
        if let Some(id) = self.overlay {
            let ex = self.example(id).unwrap();
            let sheet = ex.kind == Sheet;
            let active = ex.value != 0;
            let (top, height) = self.viewport.unwrap_or((0., l.height));
            let h = height.min(l.height).max(204.);
            let top = top.clamp(0., (l.height - h).max(0.));
            let y = if sheet {
                top + h - 206.
            } else {
                top + (h - 194.) / 2.
            };
            let w = l.inner.min(if sheet { 520. } else { 382. });
            ui.hits.clear();
            let a = rect((l.width - w) / 2., y, w, 194.);
            self.modal_bounds = a;
            p.scrim(t.paper, 0.83 * reveal);
            // The backdrop fades and the grab handle settles, with fixed hit areas.
            p.reveal_popup(a, if ui.moonrise() { reveal } else { 1. }, |p| {
                ui.dialog(
                    p,
                    id + 1,
                    a,
                    if sheet {
                        "Export settings"
                    } else if active {
                        "Restore this preset?"
                    } else {
                        "Archive this preset?"
                    },
                    if sheet {
                        if active {
                            "Return to the default palette."
                        } else {
                            "Use the current palette and timing."
                        }
                    } else if active {
                        "Return Moonrise to your list."
                    } else {
                        "You can restore it later."
                    },
                    if active {
                        "Restore"
                    } else if sheet {
                        "Apply settings"
                    } else {
                        "Archive"
                    },
                );
                if sheet {
                    p.round(
                        rect(a.cx() - 20. * reveal, a.y + 10., 40. * reveal, 4.),
                        2.,
                        t.rail,
                    )
                }
            });
        }
    }
}

// One whole device pitch per terrace. The ridge shifts with the chosen page.
pub(super) fn ridge(p: &mut Canvas, r: Rect, t: Theme, section: usize, age: f32) {
    let u = ((r.h / 30.).min(3.) * p.scale).round().max(1.) / p.scale;
    let n = (r.w / u).floor() as usize;
    let seed = section as f32 * 0.57;
    let x = r.right() - n as f32 * u;
    let y = r.bottom() - 6. * u;
    let moon_x = x + (n as f32 * 0.68).round() * u;
    let rise = (age / 0.39).clamp(0., 1.);
    let moon_y = y - (15. - 10. * (1. - rise).powi(3)).round() * u;
    for j in -7i32..=7 {
        let d = match j.abs() {
            7 => 2,
            6 => 4,
            5 => 5,
            4 | 3 => 6,
            _ => 7,
        };
        for i in -d..=d {
            p.pixel(moon_x + i as f32 * u, moon_y + j as f32 * u, u, t.accent)
        }
    }
    for i in 0..n {
        let f = i as f32 / n as f32;
        let x = x + i as f32 * u;
        let hash = (i * 127 + section * 501) % 317;
        if hash.is_multiple_of(13) && (x - moon_x).abs() > 9. * u {
            let k = (1. - (age * 3. - f).abs()).max(0.);
            p.pixel(
                x,
                y - (12 + hash % 12) as f32 * u,
                u,
                mix(t.paper, t.accent, (0.5 + k) * f.min(0.8)),
            );
        }
        for layer in 0..3 {
            let a = seed + layer as f32 * 5.2;
            let h = 8.
                + (f * 15. + a).sin() * 3.2
                + (f * 33. + a).sin() * 1.7
                + (f * 72. + a).cos() * 0.8;
            let h = (h * (1. - layer as f32 * 0.26) * ((f * 3.).min(1.))).round() as usize;
            let c = mix(t.paper, t.accent, [0.44, 0.255, 0.12][layer]);
            for j in 0..h {
                p.pixel(x, y - j as f32 * u, u, c)
            }
        }
        if hash.is_multiple_of(4) {
            p.pixel(
                x,
                y + (2 + hash % 3) as f32 * u,
                u,
                mix(t.paper, t.accent, 0.28 * f),
            )
        }
    }
}

#[test]
fn couture_preview_bounds() {
    let mut studio = Studio::default();
    studio.set_os_reduce(true);
    let mut visited = 0;
    for (section, &(_, _, demos)) in GROUPS.iter().enumerate() {
        studio.show_couture_library(section);
        for (i, &demo) in demos.iter().enumerate() {
            studio.preview(i);
            visited += 1;
            let height = match section {
                4 => 274.,
                6 => 238.,
                _ => 204.,
            };
            let bare_height = match demo {
                Slider | Name | Keys => 112.,
                Histogram => 168.,
                _ => height,
            };
            for (bare, w, h) in [
                (false, 300., height),
                (true, 240., bare_height),
                (false, 480., height),
            ] {
                studio.light = w == 480.;
                studio.transparent_tile = bare;
                studio.resize_viewport(w, h, 1.);
                studio.render(1.);
                assert!(studio.ui.couture());
                assert!(!studio.ui.hits.is_empty(), "{demo:?}");
                for hit in &studio.ui.hits {
                    let r = hit.rect;
                    assert!(
                        r.x >= 0. && r.y >= 0. && r.right() <= w && r.bottom() <= h,
                        "{demo:?} at {w}x{h} clips {r:?}"
                    );
                }
                if bare {
                    assert_eq!(studio.image.data()[3], 0);
                }
                if section == 3 {
                    // A change must be visible above the track even in isolation.
                    let hit = &studio.ui.hits[0];
                    let readout =
                        tiny_skia::IntRect::from_xywh(0, 0, w as u32, hit.rect.y as u32).unwrap();
                    let before = studio.image.clone_rect(readout).unwrap();
                    let step = studio.ui.step(hit.id, 1).unwrap();
                    studio.apply(step);
                    studio.render(1.);
                    let after = studio.image.clone_rect(readout).unwrap();
                    assert!(before.data() != after.data(), "{demo:?} at {w}");
                }
            }
        }
    }
    assert_eq!(visited, 100);
}
