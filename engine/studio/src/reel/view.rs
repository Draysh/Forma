use super::*;
use forma_engine::media::{media_action, timecode, ClipTile};
use FontStyle::*;
const LEFT: Glyph = Glyph::Custom([0, 8, 16, 32, 64, 32, 16, 8, 0]);
const RIGHT: Glyph = Glyph::Custom([0, 32, 16, 8, 4, 8, 16, 32, 0]);
const SCISSORS: Glyph = Glyph::Custom([0, 193, 162, 196, 24, 196, 162, 193, 0]);
const REMOVE: Glyph = Glyph::Custom([56, 511, 130, 170, 170, 170, 130, 130, 124]);
const MINUS: Glyph = Glyph::Custom([0, 0, 0, 0, 254, 0, 0, 0, 0]);
const PLUS: Glyph = Glyph::Custom([0, 16, 16, 16, 254, 16, 16, 16, 0]);
const BACKWARD: Glyph = Glyph::Custom([0, 64, 128, 510, 129, 65, 1, 126, 0]);
const FORWARD_ICON: Glyph = Glyph::Custom([0, 4, 2, 255, 258, 260, 256, 252, 0]);
const DOWNLOAD: Glyph = Glyph::Custom([16, 16, 16, 84, 56, 16, 0, 257, 511]);
const TILES: Glyph = Glyph::Custom([495, 297, 297, 495, 0, 495, 297, 297, 495]);
const SPK: Glyph = Glyph::Custom([0, 16, 49, 114, 466, 114, 49, 16, 0]);
const MUTED: Glyph = Glyph::Custom([0, 16, 48, 117, 466, 117, 48, 16, 0]);
const SOLO_ICON: Glyph = Glyph::Custom([0, 124, 128, 128, 124, 2, 2, 124, 0]);
fn state(ok: bool) -> ControlState {
    if ok {
        ControlState::Ready
    } else {
        ControlState::Disabled
    }
}
fn icon(ui: &mut Controls, p: &mut Canvas, id: Id, b: Rect, name: &str, g: Glyph, ok: bool) {
    ui.with_state(state(ok), |ui| ui.icon_button(p, id, b, Item::new(name, g)))
}
impl Reel {
    pub(crate) fn layout(&self, l: &mut Layout, height: f32) {
        l.mobile = l.width < 820.;
        l.inner = if l.mobile {
            (l.width - 36.).min(646.)
        } else {
            (l.width * 0.915).min(1240.)
        };
        l.left = (l.width - l.inner) / 2.;
        let h = self.preview_height(l);
        l.height = height.max(if l.mobile { h + 625. } else { h + 365. });
    }
    fn preview_height(&self, l: &Layout) -> f32 {
        if l.mobile {
            (l.inner * 4. / 9.).max(146.)
        } else {
            (l.inner * 0.639 * 4. / 9.).max(218.)
        }
    }
    pub(crate) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        viewport: Option<(f32, f32)>,
        dt: f32,
    ) {
        let t = ui.theme;
        let small = l.mobile;
        let (left, w) = (l.left, l.inner);
        let end = left + w;
        if self.transport.playing {
            self.transport
                .advance(&self.active.value().seq, FPS, dt as f64);
            self.timeline.reveal(self.transport.frame());
            ui.moving = self.transport.playing || ui.moving;
            if !self.transport.playing {
                self.revision = self.revision.wrapping_add(1)
            }
        }
        let h = self.preview_height(&l);
        let extra = if small {
            l.height - h - 625.
        } else {
            l.height - h - 365.
        };
        let y = if small {
            88. + 0.19 * extra
        } else {
            74. + 0.32 * extra
        };
        let vw = if small { w } else { w * 0.639 };
        let preview = rect(left, y + 52., vw, h);
        let name = title(self.current);
        let size = if small {
            28f32.min((w - 111.) * 28. / p.width(&name, 28., Display))
        } else {
            33.
        };
        let text = p.text(&name, left, y + 18., size, Display, t.ink);
        p.pixel(text + 6., y + 18. + size * 0.24, size * 0.15, t.accent);
        if !small {
            p.text("24 fps", text + 29., y + 20., 14., Body, t.secondary);
        }
        let right = preview.right();
        if small {
            ui.action_button(
                p,
                GRID,
                rect(right - 40., y, 40., 38.),
                Item::new("Clip library", TILES),
                false,
                Some(self.browser),
            );
        }
        icon(
            ui,
            p,
            EXPORT,
            rect(right - if small { 88. } else { 38. }, y, 38., 38.),
            "Export WAV",
            DOWNLOAD,
            true,
        );
        let frame = self.transport.frame();
        let browser = small && self.browser;
        let library = if small {
            rect(left, y + 50., w, h + 106.)
        } else {
            rect(right + 30., y, end - right - 30., h + 52.)
        };
        self.grid_area = Rect::default();
        if !browser {
            ui.register(VIDEO, preview, "Toggle playback", Role::Button);
            self.frames.draw(
                p,
                preview,
                self.current,
                frame,
                t.design.radius(if small { 16. } else { 23. }),
            );
            let transport = if small {
                rect(left, preview.bottom() + 12., w, 45.)
            } else {
                rect(left + 16., preview.bottom() - 61., vw - 32., 46.)
            };
            self.transport
                .controls(ui, p, PLAY, transport, self.sequence(), FPS);
        }
        if !small || browser {
            self.clips(ui, p, library)
        }
        let start = preview.bottom()
            + if browser {
                112.
            } else if small {
                78.
            } else {
                12. + (extra * 0.22).min(24.)
            };
        self.tracks(ui, p, rect(left, start, w, l.height - start), small);
        let (scroll, h) = viewport.unwrap_or((0., l.height));
        let view = rect(9., scroll, l.width - 18., h.min(l.height));
        self.tip.show(
            ui,
            p,
            view,
            &[
                (PLAY, "Play / pause · Space"),
                (PREV, "Previous frame"),
                (NEXT, "Next frame"),
                (LOOP, "Loop · R"),
                (SPLIT, "Split · S"),
                (CUT, "Remove section · X"),
                (UNDO, "Undo · Ctrl + Z"),
                (REDO, "Redo · Ctrl + Shift + Z"),
                (LESS, "Zoom out"),
                (MORE, "Zoom in"),
                (STAR, "Star selected clips"),
                (SAVED, "Show starred clips"),
                (EXPORT, "Export mix as WAV"),
                (CHANNELS, "Next pair of tracks"),
                (IN, "Trim start · I"),
                (OUT, "Trim end · O"),
                (MUTE + self.channel as Id, "Mute track"),
                (MUTE + self.channel as Id + 1, "Mute track"),
                (SOLO + self.channel as Id, "Solo track"),
                (SOLO + self.channel as Id + 1, "Solo track"),
                (SHIFT + self.channel as Id, "Drag to shift audio"),
                (SHIFT + self.channel as Id + 1, "Drag to shift audio"),
            ],
        );
        self.toast.paint(ui, p, view, dt);
    }
    fn clips(&mut self, ui: &mut Controls, p: &mut Canvas, r: Rect) {
        self.grid_area = r;
        let t = ui.theme;
        let n = self.order.len();
        let visible = self.grid.visible(n, 4);
        let selected = self.grid.selected();
        let multiple = selected.len() > 1;
        let compact = r.w < 300.;
        let heading = if multiple {
            format!("{} selected", selected.len())
        } else if self.saved {
            "Starred".into()
        } else {
            "Clips".into()
        };
        let x = p.text(
            &heading,
            r.x,
            r.y + 18.,
            if compact || multiple { 16. } else { 21. },
            Display,
            t.ink,
        );
        if !multiple && !compact {
            p.text(&n.to_string(), x + 11., r.y + 19., 14., Body, t.secondary);
        }
        let u = if compact { 31. } else { 36. };
        let slot = |i: f32| rect(r.right() - u * i, r.y + 1., u, 35.);
        let starred = !selected.is_empty() && selected.iter().all(|i| self.stars.contains(i));
        ui.with_state(state(!selected.is_empty()), |ui| {
            media_action(
                ui,
                p,
                STAR,
                slot(4.),
                Item::new("Star selection", Glyph::Star),
                Some(starred),
            )
        });
        media_action(
            ui,
            p,
            SAVED,
            slot(3.),
            Item::new(
                "Starred only",
                Glyph::Custom([0, 511, 130, 68, 40, 16, 16, 16, 0]),
            ),
            Some(self.saved),
        );
        for (i, id, g, label, ok) in [
            (2., BACK, LEFT, "Previous clips", visible.start > 0),
            (1., FORWARD, RIGHT, "Next clips", visible.end < n),
        ] {
            ui.with_state(state(ok), |ui| {
                media_action(ui, p, id, slot(i), Item::new(label, g), None)
            })
        }
        if n == 0 {
            p.center("No starred clips", r, 16., Label, t.secondary);
            return;
        }
        let gap = t.design.gap() + 2.;
        let width = (r.w - gap) / 2.;
        let height = (r.h - 52. - gap) / 2.;
        for (slot, i) in visible.enumerate() {
            let id = self.order[i];
            let name = title(id);
            let x = r.x + (slot % 2) as f32 * (width + gap);
            let y = r.y + 52. + (slot / 2) as f32 * (height + gap);
            let card = rect(x, y, width, height);
            self.grid.tile(
                ui,
                p,
                CLIP,
                card,
                ClipTile {
                    id,
                    name: &name,
                    starred: self.stars.contains(&id),
                },
                |p, thumb, radius| self.frames.draw(p, thumb, id, 91, radius),
            );
        }
    }
    fn tracks(&mut self, ui: &mut Controls, p: &mut Canvas, r: Rect, small: bool) {
        let t = ui.theme;
        let f = self.transport.frame();
        let edit = self.active.value();
        let seq = &edit.seq;
        let span = seq.span();
        let x = r.x;
        let y = r.y;
        let compact = r.w < 365.;
        let left = if small {
            x
        } else {
            x + if r.w < 900. { 180. } else { 210. }
        };
        let right = r.right() - 11.;
        let label = p.text(
            "Timeline",
            x,
            y + 18.,
            t.design.size(if small { 19. } else { 23. }),
            Display,
            t.ink,
        );
        if !small {
            let text = format!(
                "{}   –   {}",
                timecode(span.start, FPS),
                timecode(span.end, FPS)
            );
            p.text(&text, label + 23., y + 19., 14., Body, t.secondary);
        }
        let slot = if compact {
            34.
        } else if small {
            39.
        } else {
            43.
        };
        let bar_y = y + if small { 39. } else { 0. };
        let mut origin = if small {
            x
        } else {
            r.right() - 6. * slot - 17.
        };
        let section = seq.section(f).unwrap();
        for (id, g, name, ok) in [
            (UNDO, BACKWARD, "Undo", self.active.can_undo()),
            (REDO, FORWARD_ICON, "Redo", self.active.can_redo()),
            (
                SPLIT,
                SCISSORS,
                "Split at playhead",
                f > 0 && seq.contains(f - 1) && !seq.splits().contains(&f),
            ),
            (
                CUT,
                REMOVE,
                "Remove current section",
                section.end - section.start < seq.len(),
            ),
            (
                LESS,
                MINUS,
                "Zoom out",
                self.timeline.visible().len() < FRAMES as usize,
            ),
            (MORE, PLUS, "Zoom in", self.timeline.visible().len() > 12),
        ] {
            icon(ui, p, id, rect(origin, bar_y, slot - 5., 35.), name, g, ok);
            origin += slot + if id == REDO || id == CUT { 11. } else { 0. };
        }
        let track_label = format!("{}–{} / 8", self.channel + 1, self.channel + 2);
        let channel_rect = if small {
            rect(r.right() - 95., y, 95., 32.)
        } else {
            rect(x, bar_y + 53., left - x - 23., 35.)
        };
        let cycle = if small {
            track_label
        } else {
            format!("Audio   {track_label}")
        };
        ui.register(
            CHANNELS,
            channel_rect,
            "Next pair of audio tracks",
            Role::Button,
        );
        let c = if ui.hover == Some(CHANNELS) {
            t.accent
        } else {
            t.secondary
        };
        let a = p.text(
            &cycle,
            channel_rect.x + 4.,
            channel_rect.cy(),
            14.,
            Label,
            c,
        );
        p.glyph(RIGHT, a + 16., channel_rect.cy(), 12., c);
        let x0 = if small { x + 11. } else { left };
        let short = !small && r.h < 254.;
        let spacing = (t.design.gap() - 10.).min(((r.h - 256.) / 4.).max(0.));
        let film = rect(
            x0,
            bar_y + if short { 38. } else { 45. },
            right - x0,
            if small || short { 74. } else { 82. },
        );
        let id = self.current;
        self.timeline.filmstrip(ui, p, film, FPS, f, |p, b, n| {
            self.frames.draw(p, b, id, n, 0.)
        });
        let audio = self.sound.get_or_insert_with(|| sound::Sound::new(id));
        let mut bottom = film.bottom();
        let solo = edit.tracks.iter().any(|a| a.solo);
        for i in self.channel..self.channel + 2 {
            let row = rect(
                x0,
                bottom
                    + if small {
                        55.
                    } else if short {
                        7.
                    } else {
                        10. + spacing
                    },
                film.w,
                if small {
                    36.
                } else if short {
                    38.
                } else {
                    42. + spacing
                },
            );
            let k = i as Id;
            let tr = edit.tracks[i];
            let name = sound::NAMES[i];
            let top = if small { row.y - 45. } else { row.y };
            let width = if small { r.w } else { left - x - 21. };
            let label = if tr.offset != 0 {
                format!("{name} {:+}f", tr.offset)
            } else {
                name.into()
            };
            p.text(
                &label,
                x + 2.,
                top + if small { 21. } else { 7. },
                if tr.offset != 0 {
                    12.
                } else {
                    t.design.size(14.)
                },
                Label,
                if tr.muted { t.secondary } else { t.ink },
            );
            let gain = rect(
                if small { x + 91. } else { x },
                if small { top + 2. } else { top + 17. },
                if small { width - 153. } else { width - 36. },
                if small { 38. } else { 27. },
            );
            ui.precise_slider(
                p,
                GAIN + k,
                gain,
                &format!("{name} gain percent"),
                (0., 200.),
                tr.gain as f32,
            );
            let level = format!("{}%", tr.gain);
            let lx = if small {
                gain.right() - p.width(&level, 12., Body)
            } else {
                x + width - p.width(&level, 12., Body)
            };
            p.text(
                &level,
                lx,
                if small { top + 1. } else { top + 31. },
                12.,
                Body,
                t.secondary,
            );
            for (j, base, g, label, value) in [
                (
                    2.,
                    MUTE,
                    if tr.muted { MUTED } else { SPK },
                    "Mute",
                    tr.muted,
                ),
                (1., SOLO, SOLO_ICON, "Solo", tr.solo),
            ] {
                let u = if small { 29. } else { 24. };
                media_action(
                    ui,
                    p,
                    base + k,
                    rect(
                        x + width - j * u,
                        top + if small { 7. } else { -5. },
                        u,
                        25.,
                    ),
                    Item::new(&format!("{label} {name}"), g),
                    Some(value),
                );
            }
            let mut visual = tr;
            visual.muted |= solo && !tr.solo;
            self.timeline.waveform(
                ui,
                p,
                SHIFT + k,
                &format!("{name} offset in frames"),
                row,
                (&audio.envelopes[i], visual),
            );
            bottom = row.bottom();
        }
        self.timeline.finish(ui, p, seq, f, bottom);
    }
}
