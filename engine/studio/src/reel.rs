//! Reel, an isolated media editor using the shared frame and audio controls.
use super::*;
use forma_engine::media::{AudioTrack, ClipGrid, Sequence, Timeline, Transport};
use lake::coast::Frames;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
mod sound;
mod view;
pub use sound::RATE;
pub const FPS: u32 = 24;
pub const FRAMES: u32 = 12 * FPS;
pub const COUNT: u32 = 4096;
const TRACKS: usize = 8;
pub const PLAY: Id = 600;
pub const PREV: Id = 601;
pub const NEXT: Id = 602;
pub const LOOP: Id = 603;
pub const VIDEO: Id = 604;
pub const SPLIT: Id = 605;
pub const CUT: Id = 606;
pub const UNDO: Id = 607;
pub const REDO: Id = 608;
pub const LESS: Id = 609;
pub const MORE: Id = 610;
pub const GRID: Id = 611;
pub const STAR: Id = 612;
pub const SAVED: Id = 613;
pub const BACK: Id = 614;
pub const FORWARD: Id = 615;
pub const EXPORT: Id = 616;
pub const CHANNELS: Id = 617;
pub const SEEK: Id = 620;
pub const IN: Id = 621;
pub const OUT: Id = 622;
pub const PAN: Id = 623;
pub const GAIN: Id = 630;
pub const MUTE: Id = 640;
pub const SOLO: Id = 650;
pub const SHIFT: Id = 660;
pub const CLIP: Id = 10000;
pub const LAST_CLIP: Id = CLIP + COUNT - 1;
#[derive(Clone, PartialEq)]
struct Edit {
    seq: Sequence,
    tracks: [AudioTrack; TRACKS],
}
impl Default for Edit {
    fn default() -> Self {
        Self {
            seq: Sequence::new(FRAMES),
            tracks: [AudioTrack::default(); TRACKS],
        }
    }
}
fn title(id: Id) -> String {
    let base = [
        "Cape Light",
        "After Dark",
        "Stillwater",
        "Drift",
        "North Point",
        "Ember Bay",
        "High Tide",
        "Daybreak",
    ][id as usize % 8];
    if id < 8 {
        base.to_owned()
    } else {
        format!("{base} {}", id / 8 + 1)
    }
}
pub struct Reel {
    pub visible: bool,
    pub transport: Transport,
    pub timeline: Timeline,
    pub grid: ClipGrid,
    pub current: Id,
    pub revision: u32,
    pub output: Option<(String, Vec<u8>)>,
    sound: Option<sound::Sound>,
    active: History<Edit>,
    edits: BTreeMap<Id, History<Edit>>,
    frames: Frames,
    order: Vec<Id>,
    stars: BTreeSet<Id>,
    saved: bool,
    browser: bool,
    channel: usize,
    modifiers: (bool, bool),
    grid_area: Rect,
    scroll: f32,
    tip: Tooltip,
    toast: Toast,
}
impl Default for Reel {
    fn default() -> Self {
        let order: Vec<_> = (0..COUNT).collect();
        let mut grid = ClipGrid::default();
        grid.select(&order, 0, false, false);
        let mut transport = Transport::default();
        transport.seek(&Sequence::new(FRAMES), 91);
        Self {
            visible: false,
            transport,
            timeline: Timeline::new(SEEK, FRAMES),
            grid,
            current: 0,
            revision: 0,
            output: None,
            sound: None,
            active: History::new(Edit::default(), 64),
            edits: Default::default(),
            frames: Default::default(),
            order,
            stars: Default::default(),
            saved: false,
            browser: false,
            channel: 0,
            modifiers: (false, false),
            grid_area: Default::default(),
            scroll: 0.,
            tip: Default::default(),
            toast: Default::default(),
        }
    }
}
impl Studio {
    pub fn show_reel(&mut self) {
        self.change_view(false, false, false, false);
        self.reel.visible = true;
        self.ui.cancel();
        self.ui.focus = None;
        self.ui.hover = None;
        self.playing = false;
        self.picker = false;
        self.dirty = true;
        self.scroll = Some(0.);
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    pub fn reel_key(&mut self, key: char, primary: bool, shift: bool) -> bool {
        if !self.reel.visible || self.picker || self.commands_open() {
            return false;
        }
        if matches!(key, '←' | '→')
            && self.ui.focus.is_some_and(|id| {
                self.ui
                    .hit(id)
                    .is_some_and(|h| matches!(h.role, Role::Slider { .. }))
            })
        {
            return false;
        }
        let id = match (primary, key.to_ascii_uppercase()) {
            (true, 'Z') => {
                if shift {
                    REDO
                } else {
                    UNDO
                }
            }
            (false, ' ') => PLAY,
            (false, '←' | ',') => PREV,
            (false, '→' | '.') => NEXT,
            (false, 'S') => SPLIT,
            (false, 'X') => CUT,
            (false, 'R') => LOOP,
            (false, '+' | '=') => MORE,
            (false, '-') => LESS,
            (false, 'I' | 'O') => {
                let f = self.reel.transport.frame();
                let (id, frame) = if key.eq_ignore_ascii_case(&'i') {
                    (IN, f)
                } else {
                    (OUT, f + 1)
                };
                self.reel.active.end_group();
                self.reel.apply(Action::Set(id, frame as f32), false);
                return true;
            }
            _ => return false,
        };
        self.reel.apply(Action::Activate(id), false);
        true
    }
}
impl Reel {
    pub fn sequence(&self) -> &Sequence {
        &self.active.value().seq
    }
    pub fn track(&self, index: usize) -> AudioTrack {
        self.active.value().tracks[index]
    }
    pub fn position(&self) -> usize {
        self.sequence().output(self.transport.frame()) as usize * sound::BLOCK
    }
    pub fn pcm(&mut self) -> Arc<Vec<f32>> {
        self.sound
            .get_or_insert_with(|| sound::Sound::new(self.current))
            .pcm(self.active.value())
    }
    pub fn notify(&mut self, s: &str) {
        self.toast.show(s, None)
    }
    pub fn pause(&mut self) {
        if self.transport.playing {
            self.transport.playing = false;
            self.revision = self.revision.wrapping_add(1)
        }
    }
    pub fn leave(&mut self) {
        self.pause();
        self.visible = false;
        self.timeline.cancel();
        self.browser = false;
        self.output = None;
        self.sound = None;
        self.frames = Default::default();
        self.toast.clear();
        self.modifiers = (false, false);
    }
    pub fn modifiers(&mut self, shift: bool, primary: bool) {
        self.modifiers = (shift, primary)
    }
    pub fn pointer(&mut self, ui: &mut Controls, phase: u8, x: f32, y: f32) -> bool {
        if phase == 1 {
            self.active.end_group()
        }
        let (handled, change) = self.timeline.pointer(ui, phase, x, y);
        if let Some(action) = change {
            self.apply(action, true)
        }
        if phase >= 2 && handled {
            self.active.end_group()
        }
        handled
    }
    pub fn wheel(&mut self, x: f32, y: f32, delta: f32) -> f32 {
        if !self.grid_area.contains(x, y) {
            return delta;
        }
        self.scroll += delta;
        if self.scroll.abs() >= 65. {
            self.grid
                .page(if self.scroll > 0. { 1 } else { -1 }, self.order.len(), 4);
            self.scroll = 0.;
        }
        0.
    }
    fn refresh(&mut self) {
        self.revision = self.revision.wrapping_add(1);
        if let Some(sound) = &mut self.sound {
            sound.invalidate()
        }
        let seq = &self.active.value().seq;
        self.transport.seek(seq, self.transport.frame());
    }
    fn choose(&mut self, id: Id) {
        let Some(i) = self.order.iter().position(|&k| k == id) else {
            return;
        };
        let (extend, toggle) = self.modifiers;
        self.grid.select(&self.order, i, extend, toggle);
        if !extend && !toggle {
            self.browser = false
        }
        if self.current == id || !self.grid.selected().contains(&id) {
            return;
        }
        self.pause();
        let next = self
            .edits
            .remove(&id)
            .unwrap_or_else(|| History::new(Edit::default(), 64));
        let old = std::mem::replace(&mut self.active, next);
        if old.can_undo() || old.can_redo() {
            self.edits.insert(self.current, old);
        }
        self.toast.clear();
        self.current = id;
        self.sound = None;
        self.timeline = Timeline::new(SEEK, FRAMES);
        self.transport.seek(&self.active.value().seq, 0);
        self.refresh()
    }
    fn filter(&mut self) {
        self.order = if self.saved {
            self.stars.iter().copied().collect()
        } else {
            (0..COUNT).collect()
        };
        let i = self
            .order
            .iter()
            .position(|&id| id == self.current)
            .unwrap_or(0);
        self.grid = Default::default();
        self.grid.reveal(i);
        if self.order.get(i) == Some(&self.current) {
            self.grid.select(&self.order, i, false, false)
        }
    }
    pub fn apply(&mut self, action: Action, gesture: bool) {
        let mut edit = self.active.value().clone();
        let seq = &mut edit.seq;
        let frame = self.transport.frame();
        let mut group = None;
        match action {
            Action::Set(id, value) => {
                if !value.is_finite() {
                    return;
                }
                let v = value.round() as u32;
                if gesture {
                    group = Some(id)
                }
                match id {
                    SEEK => {
                        self.pause();
                        if !gesture && v.abs_diff(frame) == 1 {
                            self.transport.step(seq, if v < frame { -1 } else { 1 });
                        } else {
                            self.transport.seek(seq, v)
                        }
                        if !gesture {
                            self.timeline.reveal(self.transport.frame())
                        }
                        self.revision = self.revision.wrapping_add(1);
                        return;
                    }
                    IN | OUT => {
                        self.pause();
                        let span = seq.span();
                        let next = if id == IN {
                            v.min(span.end - 1)..span.end
                        } else {
                            span.start..v.clamp(span.start + 1, FRAMES)
                        };
                        if seq.trim(next) && gesture {
                            self.transport.seek(
                                seq,
                                if id == IN {
                                    seq.span().start
                                } else {
                                    seq.span().end - 1
                                },
                            )
                        }
                    }
                    PAN => {
                        self.timeline.pan(v);
                        return;
                    }
                    GAIN..=637 => edit.tracks[(id - GAIN) as usize].gain = v.min(200) as u16,
                    SHIFT..=667 => {
                        edit.tracks[(id - SHIFT) as usize].offset =
                            (value.round() as i32).clamp(1 - FRAMES as i32, FRAMES as i32 - 1)
                    }
                    _ => return,
                }
            }
            Action::Activate(id) => match id {
                PLAY | VIDEO => {
                    self.browser = false;
                    self.transport.toggle(seq);
                    self.revision = self.revision.wrapping_add(1);
                    self.timeline.reveal(self.transport.frame());
                    return;
                }
                LOOP => {
                    self.transport.looping = !self.transport.looping;
                    self.revision = self.revision.wrapping_add(1);
                    return;
                }
                PREV | NEXT => {
                    self.pause();
                    self.transport.step(seq, if id == PREV { -1 } else { 1 });
                    self.timeline.reveal(self.transport.frame());
                    return;
                }
                SPLIT => {
                    self.pause();
                    seq.split(frame);
                }
                CUT => {
                    self.pause();
                    if seq.remove(frame) {
                        self.toast
                            .show("Section removed", Some((UNDO_TOAST, "Undo")))
                    }
                }
                LESS | MORE => {
                    self.timeline.zoom(frame, id == MORE);
                    return;
                }
                UNDO | UNDO_TOAST | REDO => {
                    self.toast.clear();
                    self.pause();
                    if if id == REDO {
                        self.active.redo()
                    } else {
                        self.active.undo()
                    } {
                        self.refresh();
                        self.timeline.reveal(self.transport.frame())
                    }
                    return;
                }
                GRID => {
                    self.browser = !self.browser;
                    self.pause();
                    return;
                }
                CHANNELS => {
                    self.channel = (self.channel + 2) % TRACKS;
                    return;
                }
                BACK | FORWARD => {
                    self.grid
                        .page(if id == BACK { -1 } else { 1 }, self.order.len(), 4);
                    return;
                }
                CLIP..=LAST_CLIP => {
                    self.choose(id - CLIP);
                    return;
                }
                STAR => {
                    let ids = self.grid.selected();
                    if ids.is_empty() {
                        return;
                    }
                    if ids.iter().all(|i| self.stars.contains(i)) {
                        self.stars.retain(|i| !ids.contains(i))
                    } else {
                        self.stars.extend(ids)
                    }
                    if self.saved {
                        self.filter()
                    }
                    return;
                }
                SAVED => {
                    self.saved = !self.saved;
                    self.filter();
                    return;
                }
                EXPORT => {
                    self.pause();
                    self.output = Some((
                        format!("{} mix.wav", title(self.current)),
                        sound::wav(&self.pcm()),
                    ));
                    return;
                }
                MUTE..=647 => {
                    let t = &mut edit.tracks[(id - MUTE) as usize];
                    t.muted = !t.muted
                }
                SOLO..=657 => {
                    let t = &mut edit.tracks[(id - SOLO) as usize];
                    t.solo = !t.solo
                }
                _ => return,
            },
        }
        if edit != *self.active.value() {
            if action != Action::Activate(CUT) {
                self.toast.clear();
            }
            self.active.set(edit, group);
            self.refresh();
        }
    }
}
const UNDO_TOAST: Id = 618;
