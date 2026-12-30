//! Editorial layout for the same catalog examples, actions and recipes.
//! Headings enter independently. Control hit regions never move underneath a pointer.
use super::*;
use crate::moonrise::serif::{chapter, title};

pub(super) fn columns(w: f32, count: usize) -> usize {
    if w < 792. {
        1
    } else if w < 1160. || count == 4 {
        2
    } else {
        3
    }
}

impl Library {
    pub(crate) fn moon_layout(&self, l: &mut Layout, viewport: f32) {
        let n = self.groups[self.section].len();
        let cols = columns(l.width, n);
        l.mobile = cols == 1;
        l.inner = if l.mobile {
            (l.width - 40.).min(520.)
        } else {
            (l.width * 0.9).min(1300.)
        };
        l.left = (l.width - l.inner) * 0.5;
        let height = if self.browsing {
            let count = COUNT.div_ceil(columns(l.width, COUNT));
            if l.mobile {
                318. + count as f32 * 54.
            } else {
                320. + count as f32 * 65.
            }
        } else {
            self.moon_top(l.width, n)
        };
        l.height = height.max(viewport);
    }
    fn moon_spacing(&self, width: f32) -> (f32, f32) {
        let picks = self.section == 4;
        if width < 792. {
            (254., if picks { 294. } else { 188. })
        } else if picks {
            (238., 274.)
        } else if width < 1160. {
            (251., 195.)
        } else {
            (291., 218.)
        }
    }
    pub(crate) fn moon_top(&self, width: f32, index: usize) -> f32 {
        let (top, stride) = self.moon_spacing(width);
        let examples = &self.groups[self.section];
        let count = columns(width, examples.len());
        if count > 1 {
            let row = if index == examples.len() {
                index.div_ceil(count)
            } else {
                index / count
            };
            return top + row as f32 * stride;
        }
        top + examples
            .iter()
            .take(index)
            .map(|ex| self.row_height(ex, stride))
            .sum::<f32>()
    }

    fn row_height(&self, ex: &Example, stride: f32) -> f32 {
        if !self.reference
            && ex.value == 0
            && matches!(
                ex.kind,
                Accordion | Reason | Tools | Sources | Expandable | Log
            )
        {
            124.
        } else {
            stride
        }
    }

    // Only disclosures resize the column. Slider motion, text entry and
    // other continuous input keep their target geometry throughout a drag.
    pub(crate) fn reflow_after(&self, action: Action) -> bool {
        let Action::Activate(id) = action else {
            return false;
        };
        if id == REFERENCE {
            return true;
        }
        if self.reference || self.browsing {
            return false;
        }
        id.checked_sub(self.base())
            .and_then(|offset| self.groups[self.section].get((offset / 100) as usize))
            .is_some_and(|ex| {
                matches!(
                    ex.kind,
                    Accordion | Reason | Tools | Sources | Expandable | Log
                )
            })
    }

    pub(crate) fn moon_copy(&mut self, id: Id, couture: bool) -> Option<String> {
        if !self.reference {
            return self.copy_text(id);
        }
        let index = id.checked_sub(RECIPE)? as usize;
        let demo = GROUPS[self.section].2.get(index)?;
        let snippet = demo.profile_recipe(couture).snippet();
        if couture {
            return Some(snippet);
        }
        Some(format!("// Configure once on your Controls before drawing:\n// ui.set_moonrise(true);\n{snippet}"))
    }

    fn directory(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout) {
        let t = ui.theme;
        let x = l.left;
        let small = l.mobile;
        chapter(
            p,
            rect(
                x,
                if small { 83. } else { 104. },
                if small {
                    l.inner
                } else {
                    (l.inner * 0.56).min(570.)
                },
                if small { 54. } else { 78. },
            ),
            "Library",
            t,
            1.,
        );
        let w = if small {
            l.inner
        } else {
            l.inner.min(1040.) * 0.39
        };
        let r = rect(
            l.left + l.inner - w,
            if small { 159. } else { 122. },
            w,
            46.,
        );
        ui.text_input(
            p,
            SEARCH,
            r,
            Item::new("Find a control", Glyph::Search),
            &mut self.search,
            false,
        );
        let term = self.search.value().trim().to_lowercase();
        let cols = columns(l.width, COUNT);
        let gap = if small { 0. } else { 36. };
        let row = if small { 54. } else { 65. };
        let width = (l.inner - gap * (cols - 1) as f32) / cols as f32;
        let mut i = 0;
        for (index, &(label, icon, items)) in GROUPS.iter().enumerate() {
            let name = if label.to_lowercase().contains(&term) {
                label
            } else if let Some(item) = items.iter().find(|item| item.moon_matches(&term)) {
                item.moon_title()
            } else {
                continue;
            };
            let a = rect(
                x + (i % cols) as f32 * (width + gap),
                if small { 228. } else { 242. } + (i / cols) as f32 * row,
                width,
                row - 6.,
            );
            i += 1;
            let id = NAV + index as Id;
            let selected = index == self.section;
            ui.register(id, a, name, Role::Choice(selected));
            let h = ui.hover_amount(id);
            let ink = mix(if selected { t.accent } else { t.ink }, t.accent, h);
            if h > 0.015 {
                p.round(a, 16., mix(t.paper, t.ink, 0.07 * h));
            }
            if selected {
                // One engraved marker in the directory, aligned to the icon column.
                moonrise_star(p, a.x + 21., a.cy(), (a.h * 0.41).min(20.), ink, h);
            } else {
                let icon = moon_group_icon(icon);
                ui.animated_glyph(p, id, icon, a.x + 21., a.cy(), 19., ink);
            }
            let size = 20_f32.min((a.w - 78.) / p.width(name, 1., Body));
            p.text(name, a.x + 49., a.cy(), size, Body, ink);
            if h > 0.02 {
                p.glyph(Glyph::Right, a.right() - 20., a.cy(), 16., ink);
            }
        }
        if small {
            let y = 244. + i.max(1) as f32 * row;
            for (id, label, left) in [
                (EDITOR, "Preset editor", x),
                (id::PANEL, "Keyboard", x + l.inner / 2.),
            ] {
                let b = rect(left, y, l.inner / 2., 44.);
                ui.register(id, b, label, Role::Button);
                p.text(
                    label,
                    left + 4.,
                    b.cy(),
                    16.,
                    Label,
                    mix(t.secondary, t.ink, ui.hover_amount(id)),
                );
            }
        }
        if i == 0 {
            p.text("No matches", x, 267., 18., Body, t.secondary);
        }
    }

    pub(super) fn moon_paint(
        &mut self,
        p: &mut Canvas,
        ui: &mut Controls,
        l: Layout,
        notice: Option<(Id, bool, f32)>,
    ) {
        if self.browsing {
            self.directory(ui, p, l);
            return;
        }
        let t = ui.theme;
        let small = l.mobile;
        let x = l.left;
        let end = x + l.inner;
        let n = self.groups[self.section].len();
        let cols = columns(l.width, n);
        let (top, stride) = self.moon_spacing(l.width);
        let hero_y = if small { 120. } else { top * 0.56 };
        let hero_h = if small {
            l.inner * 0.17
        } else {
            (top * 0.315).min(92.)
        };
        let remain = if small {
            l.inner
        } else {
            (l.inner - 310.).min(730.)
        };
        let appear = if !ui.playful() {
            1.
        } else {
            (self.age / 0.415).clamp(0., 1.)
        };
        chapter(
            p,
            rect(x, hero_y - hero_h * 0.5, remain, hero_h),
            GROUPS[self.section].0,
            t,
            appear,
        );
        let y = if small { 193. } else { hero_y + 12. };
        let a = rect(if small { x } else { end - 272. }, y - 20., 95., 40.);
        ui.register(REFERENCE, a, "Toggle Rust reference", Role::Button);
        let h = ui.hover_amount(REFERENCE);
        let ink = mix(
            if self.reference {
                t.accent
            } else {
                t.secondary
            },
            t.ink,
            h,
        );
        let label = if self.reference {
            ui.animated_glyph(p, REFERENCE, Glyph::Grid, a.x + 10., y, 17., ink);
            "Demos"
        } else {
            // Angled brackets distinguish code from a favorite action.
            for d in [-1., 1.] {
                let x = a.x + 10.;
                p.line(
                    &[(x + d * 5., y - 4.), (x + d * 9., y), (x + d * 5., y + 4.)],
                    1.45,
                    ink,
                );
            }
            p.line(&[(a.x + 8., y + 6.), (a.x + 12., y - 6.)], 1.15, ink);
            "Rust"
        };
        p.text(label, a.x + 27., y, 16., Label, ink);
        let index = format!("{:02} / {COUNT}", self.section + 1);
        let counter = rect(end - 163., y - 8., 54., 16.);
        if ui.couture() {
            p.center(&index, counter, 14., Body, t.secondary);
        } else {
            title(p, counter, &index, t.secondary);
        }
        let prev = (self.section + COUNT - 1) % COUNT;
        for (i, (id, name, direction)) in [
            (NAV + prev as Id, "Previous section", -1.),
            (NEXT, "Next section", 1.),
        ]
        .into_iter()
        .enumerate()
        {
            let b = rect(end - 89. + i as f32 * 47., y - 21., 42., 42.);
            let face = ui.keycap(p, id, b, name, false, ui.feel.release);
            let cx = face.cx() + (face.w - b.w).max(0.) * direction;
            p.line(
                &[(cx - 6.5 * direction, y), (cx + 6.5 * direction, y)],
                1.65,
                t.ink,
            );
            p.line(
                &[
                    (cx + direction, y - 5.5),
                    (cx + 6.5 * direction, y),
                    (cx + direction, y + 5.5),
                ],
                1.65,
                t.ink,
            );
        }
        let gap = if small {
            0.
        } else {
            (l.inner * 0.052).min(76.)
        };
        let width = (l.inner - gap * (cols - 1) as f32) / cols as f32;
        let base = self.base();
        for i in 0..n {
            let left = x + (i % cols) as f32 * (width + gap);
            let y = self.moon_top(l.width, i);
            let row = if small {
                self.row_height(&self.groups[self.section][i], stride)
            } else {
                stride
            };
            let example = &mut self.groups[self.section][i];
            let ease = if ui.reduced {
                0.
            } else {
                (1. - ((self.age - i as f32 * 0.023) / 0.31).clamp(0., 1.)).powi(3)
            };
            let label = example.kind.moon_title();
            let mut available = width;
            if !(self.reference || (ui.couture() && example.kind == Slider)) {
                if let Some(value) = example.scale_readout() {
                    // Reserve the widest reading so the title never resizes mid-drag.
                    let max_text = match example.kind {
                        Histogram => "Bin 16   ·   100%",
                        Ratio => "100 : 100",
                        Ruler => "100 px",
                        Steps => "7 of 7",
                        _ => "100%",
                    };
                    if ui.couture() {
                        let h = 26.;
                        let w = p.couture_width(&value, h).min(width * 0.46);
                        p.couture_text(
                            rect(left + width - w, y - h / 2., w, h),
                            &value,
                            if ui.dragging(base + i as Id * 100) {
                                t.accent
                            } else {
                                t.ink
                            },
                        );
                        available -= p.couture_width(max_text, h).min(width * 0.46) + 12.;
                    } else {
                        let size = t
                            .design
                            .size(18.)
                            .min(width * 0.43 / p.width(max_text, 1., Body));
                        let value_width = p.width(&value, size, Body);
                        let active = ui.dragging(base + i as Id * 100);
                        let ink = mix(t.secondary, t.ink, if active { 1. } else { 0.46 });
                        p.text(
                            &value,
                            left + width - value_width,
                            y + 9. * ease,
                            size,
                            Body,
                            mix(ink, t.paper, ease * 0.45),
                        );
                        available -= p.width(max_text, size, Body) + 12.;
                    }
                }
            }
            // Small typeset captions give the live control the brightest
            // line in its column. Catalog titles are fixed ASCII copy.
            let caption = label.to_ascii_uppercase();
            let tracking = if ui.couture() { 0.15 } else { 0.115 };
            let unit = p.width(&caption, 1., Body) + tracking * caption.len() as f32;
            let size = t.design.size(12.5).min(available / unit);
            let c = if self.spotlight == Some(i) {
                t.accent
            } else if ui.couture() {
                t.ink
            } else {
                t.secondary
            };
            let mut pen = left;
            for ch in caption.chars() {
                let mut buf = [0; 4];
                pen = p.text(
                    ch.encode_utf8(&mut buf),
                    pen,
                    y + 6. * ease,
                    size,
                    Body,
                    mix(c, t.paper, ease * 0.35),
                ) + tracking * size;
            }
            let area = rect(left, y + 36., width, row - 72.);
            if self.reference {
                example.kind.profile_recipe(ui.couture()).paint(
                    ui,
                    p,
                    RECIPE + i as Id,
                    area,
                    label,
                    notice,
                );
            } else {
                example.paint(ui, p, base + i as Id * 100, area, notice);
            }
        }
        self.paint_overlay(p, ui, l);
    }
}
