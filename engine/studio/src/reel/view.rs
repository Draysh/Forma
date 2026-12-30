use super::*;
use forma_engine::media::{media_action, timecode, ClipTile};
use FontStyle::*;
pub(super) fn state(ok: bool) -> ControlState {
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
        if self.room.visible {
            return self.room_layout(l, height);
        }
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
        file_filter: &mut TextField,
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
        if self.room.visible {
            let (scroll, h) = viewport.unwrap_or((0., l.height));
            return self.room_paint(
                ui,
                p,
                l,
                rect(9., scroll, l.width - 18., h.min(l.height)),
                dt,
                file_filter,
            );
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
        let text = if ui.couture() {
            let h = size * 0.83;
            let width = p.couture_width(&name, h).min(vw - 106.);
            p.couture_text(rect(left, y + 18. - h / 2., width, h), &name, t.ink);
            left + width
        } else {
            let end = p.text(&name, left, y + 18., size, Display, t.ink);
            p.pixel(end + 6., y + 18. + size * 0.24, size * 0.15, t.accent);
            end
        };
        if !small {
            p.text("24 fps", text + 29., y + 20., 14., Body, t.secondary);
        }
        let right = preview.right();
        if small {
            ui.action_button(
                p,
                GRID,
                rect(right - 40., y, 40., 38.),
                Item::new("Clip library", Glyph::Grid),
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
            Glyph::Download,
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
            self.frames.draw_player(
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
        let (scroll, h) = viewport.unwrap_or((0., l.height));
        let view = rect(9., scroll, l.width - 18., h.min(l.height));
        self.tracks(ui, p, rect(left, start, w, l.height - start), small, view);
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
                Item::new("Star selection", Glyph::Favorite),
                Some(starred),
            )
        });
        media_action(
            ui,
            p,
            SAVED,
            slot(3.),
            Item::new("Starred only", Glyph::Filter),
            Some(self.saved),
        );
        for (i, id, g, label, ok) in [
            (2., BACK, Glyph::Left, "Previous clips", visible.start > 0),
            (1., FORWARD, Glyph::Right, "Next clips", visible.end < n),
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
    pub(super) fn tracks(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        r: Rect,
        small: bool,
        view: Rect,
    ) {
        let t = ui.theme;
        let f = self.transport.frame();
        let edit = self.active.value();
        let seq = &edit.seq;
        let span = seq.span();
        let x = r.x;
        let y = r.y;
        let mixer = self.room.mixer;
        let compact = r.w < 365.;
        let gutter = if compact { 139. } else { 168. };
        let left = if mixer {
            x + gutter + 33.
        } else if small {
            x
        } else {
            x + if r.w < 900. { 180. } else { 210. }
        };
        let right = r.right() - 11.;
        let label = p.text(
            if mixer { "Mixer" } else { "Timeline" },
            x,
            y + 18.,
            t.design.size(if small { 19. } else { 23. }),
            Display,
            t.ink,
        );
        let mut next = label + 23.;
        if self.room.visible && !mixer {
            if compact {
                let b = rect(x + r.w - 170., y + 2., 68., 32.);
                let face = ui.keycap(p, cutroom::MIXER, b, "Mixer", false, ui.feel.release);
                p.center("Mixer", face, 13., Label, t.ink);
                next = b.right() + 15.;
            } else {
                let b = rect(next, y + 1., 100., 34.);
                ui.compact_button(
                    p,
                    cutroom::MIXER,
                    b,
                    "Mixer",
                    Some(Glyph::Sine),
                    ButtonStyle::Secondary,
                );
                next = b.right() + 20.;
            }
        }
        if ui.hit(PLAY).is_none_or(|hit| hit.rect.bottom() <= r.y)
            && !small
            && !mixer
            && next + 153. < r.right() - 277.
        {
            let text = format!(
                "{}   –   {}",
                timecode(span.start, FPS),
                timecode(span.end, FPS)
            );
            p.text(&text, next, y + 19., 14., Body, t.secondary);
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
            (UNDO, Glyph::Undo, "Undo", self.active.can_undo()),
            (REDO, Glyph::Redo, "Redo", self.active.can_redo()),
            (
                SPLIT,
                Glyph::Scissors,
                "Split at playhead",
                f > 0 && seq.contains(f - 1) && !seq.splits().contains(&f),
            ),
            (
                CUT,
                Glyph::Remove,
                "Remove current section",
                section.end - section.start < seq.len(),
            ),
            (
                LESS,
                Glyph::Minus,
                "Zoom out",
                self.timeline.visible().len() < FRAMES as usize,
            ),
            (
                MORE,
                Glyph::Plus,
                "Zoom in",
                self.timeline.visible().len() > 12,
            ),
        ] {
            icon(ui, p, id, rect(origin, bar_y, slot - 5., 35.), name, g, ok);
            origin += slot + if id == REDO || id == CUT { 11. } else { 0. };
        }
        if mixer {
            p.text("8 tracks", label + 16., y + 19., 14., Label, t.secondary);
            p.text("Gain", x + 34., bar_y + 77., 13., Label, t.secondary);
            p.text("Solo", left - 36., bar_y + 77., 13., Label, t.secondary);
        } else {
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
            p.glyph(Glyph::Right, a + 16., channel_rect.cy(), 12., c);
        }
        let x0 = if small && !mixer { x + 11. } else { left };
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
        let indices = if mixer {
            0..TRACKS
        } else {
            self.channel..self.channel + 2
        };
        for i in indices {
            let row = if mixer {
                rect(x0, bottom + 6., film.w, 40.)
            } else {
                rect(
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
                )
            };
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
            // The desktop timeline shares its channel strip with the mixer.
            // Keep the full-width phone controls above each waveform.
            if mixer || (self.room.visible && !small) {
                let strip = (left - x - 33.).min(168.);
                ui.gain_row(
                    p,
                    [MUTE + k, GAIN + k],
                    rect(x, row.cy() - 20., strip, 40.),
                    GainRow {
                        name: &label,
                        gain: tr.gain,
                        muted: tr.muted,
                    },
                );
                media_action(
                    ui,
                    p,
                    SOLO + k,
                    rect(left - 36., row.cy() - 14., 28., 28.),
                    Item::new(&format!("Solo {name}"), Glyph::Solo),
                    Some(tr.solo),
                );
            } else {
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
                    tr.gain,
                );
                let level = format!("{:.0}%", tr.gain);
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
                        if tr.muted {
                            Glyph::Muted
                        } else {
                            Glyph::Speaker
                        },
                        "Mute",
                        tr.muted,
                    ),
                    (1., SOLO, Glyph::Solo, "Solo", tr.solo),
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
        self.timeline.preview(ui, p, seq, FPS, view, |p, b, n| {
            self.frames.draw(p, b, id, n, 8.)
        });
    }
}
