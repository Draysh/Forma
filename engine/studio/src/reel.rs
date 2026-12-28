//! Reel, an isolated media editor using the shared frame and audio controls.
use super::*;
use forma_engine::media::{AudioTrack, ClipGrid, Sequence, Timeline, Transport};
use lake::coast::Frames;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};
mod actions;
pub mod cutroom;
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
    tracks: [AudioTrack<f32>; TRACKS],
}
impl Default for Edit {
    fn default() -> Self {
        Self {
            seq: Sequence::new(FRAMES),
            tracks: [AudioTrack::default().with_gain(100.); TRACKS],
        }
    }
}
pub(crate) fn title(id: Id) -> String {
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
    pub room: cutroom::Cutroom,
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
    wheel_until: Option<f64>,
    now: f64,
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
            room: Default::default(),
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
            wheel_until: None,
            now: 0.,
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
}
impl Reel {
    pub fn sequence(&self) -> &Sequence {
        &self.active.value().seq
    }
    pub fn track(&self, index: usize) -> AudioTrack {
        let track = self.precise_track(index);
        track.with_gain(track.gain.round() as u16)
    }
    pub fn precise_track(&self, index: usize) -> AudioTrack<f32> {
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
    pub fn export_result(&mut self, success: bool, message: &str) {
        if success {
            self.toast.saved(message);
        } else {
            self.toast.show_with(Feedback::Warning, message, None);
        }
    }
    pub fn notify(&mut self, s: &str) {
        self.toast.enqueue(s)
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
        self.room.cancel();
        self.room.visible = false;
        self.room.gallery = Default::default();
        self.room.cinema = false;
        self.room.mixer = false;
        self.room.inspecting = false;
        self.wheel_until = None;
        self.room.overlay = Default::default();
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
        if self.room.overlay.top().is_some() {
            if phase == 1 && !self.room.bounds.contains(x, y) {
                self.room.overlay.close(ui);
                return true;
            }
            return false;
        }
        if self.room.cinema {
            return false;
        }
        if self.room.gallery.visible {
            self.room.gallery.cursor = (phase != 3).then_some(x);
            return false;
        }
        if self.room.visible && !self.room.mixer {
            if self.room.panels.wide && self.room.panels.dock.pointer(ui, phase, x, y) {
                return true;
            }
            if (self.room.files.bounds.contains(x, y) || self.room.files.list.dragging())
                && self.room.files.list.pointer(phase, x, y)
            {
                ui.cancel_pointer();
                return true;
            }
            if self.transfer_clip(ui, phase, x, y) {
                return true;
            }
        }
        if phase == 1 {
            self.wheel_until = None;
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
    pub(crate) fn sync_clock(&mut self, now: f64) {
        if now.is_finite() && now >= self.now {
            self.now = now;
            if self.wheel_until.is_some_and(|end| now >= end) {
                self.active.end_group();
                self.wheel_until = None;
            }
        }
    }
    pub(crate) fn gain_wheel(&mut self, ui: &Controls, x: f32, y: f32, by: f32) -> bool {
        if !self.room.mixer || by == 0. || !by.is_finite() {
            return false;
        }
        let Some(hit) = ui.hits.iter().find(|h| {
            (GAIN..GAIN + TRACKS as u32).contains(&h.id)
                && h.state.enabled()
                && h.rect.contains(x, y)
        }) else {
            return false;
        };
        if !(GAIN..GAIN + TRACKS as u32).any(|id| ui.dragging(id)) {
            let current = self.precise_track((hit.id - GAIN) as usize).gain;
            if self.wheel_until.is_none() {
                self.active.end_group()
            }
            self.apply(Action::Set(hit.id, (current - by.signum()).round()), true);
            self.wheel_until = Some(self.now + 0.35);
        }
        true
    }
    pub fn wheel(&mut self, x: f32, y: f32, delta: f32) -> f32 {
        if self.room.overlay.top().is_some() {
            return 0.;
        }
        if self.room.visible && self.room.files.bounds.contains(x, y) {
            return self.room.files.list.scroll(delta);
        }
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
                    GAIN..=637 => edit.tracks[(id - GAIN) as usize].gain = value.clamp(0., 200.),
                    SHIFT..=667 => {
                        edit.tracks[(id - SHIFT) as usize].offset =
                            (value.round() as i32).clamp(1 - FRAMES as i32, FRAMES as i32 - 1)
                    }
                    _ => return,
                }
            }
            Action::Activate(id) => match id {
                IN | OUT => {
                    self.active.end_group();
                    self.apply(
                        Action::Set(id, (frame + u32::from(id == OUT)) as f32),
                        false,
                    );
                    return;
                }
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
                UNDO_TOAST if self.toast.action_id() != Some(UNDO_TOAST) => return,
                UNDO | UNDO_TOAST | REDO => {
                    if id == UNDO_TOAST {
                        self.toast.dismiss();
                    } else {
                        self.toast.clear();
                    }
                    self.pause();
                    if if id == REDO {
                        self.active.redo()
                    } else {
                        self.active.undo()
                    } {
                        self.timeline.cancel();
                        self.timeline.edited(seq, &self.active.value().seq);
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
                    let (bits, target) = if self.room.inspecting {
                        (self.room.export.bits(), self.room.export.target())
                    } else {
                        (16, None)
                    };
                    let Some(wav) = sound::wav(&self.pcm(), bits, target) else {
                        return;
                    };
                    self.pause();
                    self.output = Some((format!("{} mix.wav", title(self.current)), wav));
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
            if matches!(action, Action::Activate(SPLIT | CUT)) {
                self.timeline.edited(&self.active.value().seq, &edit.seq);
            }
            self.active.set(edit, group);
            self.refresh();
        }
    }
}
const UNDO_TOAST: Id = 618;
