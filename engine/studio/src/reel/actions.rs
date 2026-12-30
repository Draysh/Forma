//! Menu entries and key equivalents share stable IDs. The active view resolves
//! commands before rendering the palette, while its hits are still available.
use super::*;
use cutroom::{CLOCK, FAVORITE, GUIDES, INDEX, LEFT, MOVE, REPLAY, RESTORE, RIGHT, TABS};

const MEDIA: &[(Id, char, &str, Glyph)] = &[
    (PLAY, ' ', "Play / pause", Glyph::Play),
    (PREV, ',', "Previous frame", Glyph::PreviousFrame),
    (NEXT, '.', "Next frame", Glyph::NextFrame),
    (LOOP, 'R', "Loop playback", Glyph::Repeat),
    (SPLIT, 'S', "Split at playhead", Glyph::Scissors),
    (CUT, 'X', "Remove current section", Glyph::Remove),
    (MORE, '=', "Zoom in", Glyph::Plus),
    (LESS, '-', "Zoom out", Glyph::Minus),
    (IN, 'I', "Set trim start", Glyph::TrimStart),
    (OUT, 'O', "Set trim end", Glyph::TrimEnd),
    (UNDO, 'Z', "Undo edit", Glyph::Undo),
    (REDO, 'Z', "Redo edit", Glyph::Redo),
];
impl Reel {
    fn bindings(&self) -> Vec<(Id, char, &'static str, Glyph)> {
        let mut actions = vec![];
        if self.room.cinema {
            actions.push((cutroom::CINEMA, 'C', "Exit cinema", cutroom::SCREEN));
            actions.extend_from_slice(&MEDIA[..4]);
            return actions;
        }
        if self.room.visible {
            actions.push((
                cutroom::GALLERY,
                'V',
                if self.room.gallery.visible {
                    "Leave clip library"
                } else {
                    "Open clip library"
                },
                Glyph::Grid,
            ));
            if self.room.gallery.visible {
                return actions;
            }
            actions.push((
                cutroom::MIXER,
                'M',
                if self.room.mixer {
                    "Back to editor"
                } else {
                    "Open mixer"
                },
                Glyph::Sine,
            ));
            if self.room.mixer {
                actions.push((
                    cutroom::INSPECT,
                    'A',
                    if self.room.inspecting {
                        "Back to mixer"
                    } else {
                        "Audio export settings"
                    },
                    Glyph::Filter,
                ));
                actions.push((EXPORT, 'E', "Export mix as WAV", Glyph::Download));
                actions.extend_from_slice(MEDIA);
                return actions;
            }
            actions.extend([
                (cutroom::CINEMA, 'C', "Cinema mode", cutroom::SCREEN),
                (REPLAY, 'P', "Play from start", Glyph::Restart),
                (
                    GUIDES,
                    'H',
                    if self.room.guides {
                        "Hide grid"
                    } else {
                        "Show grid"
                    },
                    Glyph::Grid,
                ),
                (
                    FAVORITE,
                    'F',
                    self.star_label(self.current),
                    Glyph::Favorite,
                ),
                (EXPORT, 'E', "Export mix as WAV", Glyph::Download),
                (
                    CLOCK,
                    'T',
                    if self.room.clock {
                        "Hide timecode"
                    } else {
                        "Show timecode"
                    },
                    Glyph::Clock,
                ),
                (INDEX, 'B', "Browse files", Glyph::Folder),
            ]);
            if self.room.panels.wide {
                actions.extend([
                    (LEFT, '[', "Toggle left panel", Glyph::Sidebar),
                    (RIGHT, ']', "Toggle right panel", Glyph::Sidebar),
                ]);
            }
        }
        actions.extend_from_slice(MEDIA);
        actions
    }
    pub(crate) fn clip_commands(&self, ui: &Controls, list: &mut Vec<Command>) {
        for (id, key, label, icon) in self.bindings() {
            if ui.hit(id).is_some_and(|h| !h.state.enabled()) {
                continue;
            }
            let hint = match id {
                UNDO => "Ctrl/⌘ Z".into(),
                REDO => "Ctrl/⌘ Shift Z".into(),
                PLAY => "Space".into(),
                _ => key.to_string(),
            };
            list.push(Command::new(id, label, icon, "editor").with_hint(hint));
        }
        if self.room.visible
            && !self.room.mixer
            && !self.room.gallery.visible
            && !self.room.cinema
            && self.room.panels.wide
        {
            list.push(Command::new(
                RESTORE,
                "Reset workspace",
                Glyph::Reset,
                "restore layout panels",
            ));
            for (i, (tab, name)) in TABS.iter().enumerate() {
                let right = self.room.panels.dock.side(*tab) == Some(0);
                let side = if right { "right" } else { "left" };
                list.push(Command::new(
                    MOVE + i as Id,
                    format!("Move {name} to the {side}"),
                    if right { Glyph::Right } else { Glyph::Left },
                    "dock tabs panel",
                ));
            }
        }
    }
}

impl Studio {
    pub fn reel_key(&mut self, key: char, primary: bool, shift: bool) -> bool {
        if !self.reel.visible
            || self.picker
            || self.commands_open()
            || self.reel.room.overlay.top().is_some()
        {
            return false;
        }
        let focus = self.ui.focus.and_then(|id| self.ui.hit(id));
        if focus.is_some_and(|h| h.role == Role::Text)
            || key == ' ' && focus.is_some() && !self.reel.room.gallery.visible
        {
            return false;
        }
        if matches!(key, '←' | '→' | '↑' | '↓' | '⇤' | '⇥' | '⇞' | '⇟')
            && focus.is_some_and(|h| matches!(h.role, Role::Slider { .. }))
        {
            return false;
        }
        if self.reel.room.gallery.visible
            && primary
            && !shift
            && key.eq_ignore_ascii_case(&'f')
            && self.ui.hit(cutroom::SEARCH_CLIPS).is_some()
        {
            self.ui.focus = Some(cutroom::SEARCH_CLIPS);
            self.components.gallery_filter.select(0, usize::MAX);
            self.scroll = Some(0.);
            return true;
        }
        if self.reel.room.gallery.visible && !primary {
            if let Some(hit) = focus.filter(|h| (CLIP..=LAST_CLIP).contains(&h.id)) {
                if key == ' ' {
                    let pick = cutroom::PICK + hit.id - CLIP;
                    self.reel.modifiers(shift, false);
                    self.apply(Action::Activate(pick));
                    self.reel.modifiers(false, false);
                    return true;
                }
            }
        }
        if self.reel.room.visible && !primary && !self.reel.room.gallery.visible {
            if self.reel.room.inspecting {
                let depth = cutroom::BITS;
                match (focus.map(|h| h.id), key) {
                    (Some(id), '←' | '→') if id == depth || id == depth + 1 => {
                        let next = depth + Id::from(key == '→');
                        self.ui.focus = Some(next);
                        self.apply(Action::Activate(next));
                        return true;
                    }
                    (Some(cutroom::LEVEL), '↑' | '↓') => {
                        self.apply(Action::Activate(cutroom::LEVEL));
                        return true;
                    }
                    _ => {}
                }
            }
            let by = match key {
                '↑' => -1,
                '↓' => 1,
                '⇞' => -self.reel.room.files.page_size(),
                '⇟' => self.reel.room.files.page_size(),
                '⇤' => -100000,
                '⇥' => 100000,
                _ => 0,
            };
            if by != 0 {
                if let Some(next) = focus.and_then(|hit| self.reel.room.files.step(hit.id, by)) {
                    self.ui.focus = Some(next);
                    return true;
                }
                return false;
            }
        }
        let key = match key {
            '←' => ',',
            '→' => '.',
            '+' => '=',
            k => k.to_ascii_uppercase(),
        };
        let Some((id, ..)) = self.reel.bindings().into_iter().find(|&(id, k, ..)| {
            k == key && primary == matches!(id, UNDO | REDO) && (!primary || shift == (id == REDO))
        }) else {
            return false;
        };
        // The key may arrive between a press and the next painted toolbar.
        let enabled = match id {
            UNDO => self.reel.active.can_undo(),
            REDO => self.reel.active.can_redo(),
            _ => self.ui.hit(id).is_none_or(|h| h.state.enabled()),
        };
        if enabled {
            self.apply(Action::Activate(id));
        }
        true
    }
}
