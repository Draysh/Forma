//! Reusable desktop application controls. All coordinates are logical pixels.
use crate::{mix, rect, Canvas, Controls, FontStyle::Label, Id, Item, Layer, Rect, Role, Spring};

/// Bounded snapshot history. Pass the same group while typing or dragging,
/// then end_group at the next gesture boundary. None is a discrete change.
pub struct History<T> {
    current: T,
    past: std::collections::VecDeque<T>,
    future: Vec<T>,
    limit: usize,
    group: Option<Id>,
}
impl<T: PartialEq> History<T> {
    pub fn new(current: T, limit: usize) -> Self {
        Self {
            current,
            past: Default::default(),
            future: Vec::new(),
            limit,
            group: None,
        }
    }
    pub fn value(&self) -> &T {
        &self.current
    }
    pub fn set(&mut self, next: T, group: Option<Id>) {
        if next == self.current {
            return;
        }
        let old = std::mem::replace(&mut self.current, next);
        if self.limit > 0 && (group.is_none() || group != self.group) {
            if self.past.len() == self.limit {
                self.past.pop_front();
            }
            self.past.push_back(old);
        }
        self.future.clear();
        self.group = group;
    }
    pub fn end_group(&mut self) {
        self.group = None;
    }
    pub fn can_undo(&self) -> bool {
        !self.past.is_empty()
    }
    pub fn can_redo(&self) -> bool {
        !self.future.is_empty()
    }
    pub fn undo(&mut self) -> bool {
        self.end_group();
        let Some(prev) = self.past.pop_back() else {
            return false;
        };
        self.future.push(std::mem::replace(&mut self.current, prev));
        true
    }
    pub fn redo(&mut self) -> bool {
        self.end_group();
        let Some(next) = self.future.pop() else {
            return false;
        };
        self.past
            .push_back(std::mem::replace(&mut self.current, next));
        true
    }
}

/// Width of a leading pane. A collapsed rail preserves the expanded width.
pub struct SplitPane {
    width: f32,
    min: f32,
    max: f32,
    rail: f32,
    drag: Option<f32>,
    pub collapsed: bool,
}
impl SplitPane {
    pub fn new(width: f32, min: f32, max: f32, rail: f32) -> Self {
        Self {
            width: width.clamp(min, max),
            min,
            max,
            rail,
            drag: None,
            collapsed: false,
        }
    }
    pub fn expanded_width(&self) -> f32 {
        self.width
    }
    pub fn width(&self) -> f32 {
        if self.collapsed {
            self.rail
        } else {
            self.width
        }
    }
    /// Ease only the collapse transition. Resizing follows the pointer directly.
    pub fn animated_width(&self, ui: &mut Controls, id: Id) -> f32 {
        let v = ui
            .animate(
                id,
                10,
                if self.collapsed { 1. } else { 0. },
                Spring::new(480., 43.),
            )
            .clamp(0., 1.);
        self.width + (self.rail - self.width) * v
    }
    pub fn dragging(&self) -> bool {
        self.drag.is_some()
    }
    pub fn cancel(&mut self) {
        self.drag = None
    }
    pub fn resize(&mut self, width: f32) {
        self.width = width.clamp(self.min, self.max);
    }
    /// Route pointer phases here before Controls::pointer. The handle also
    /// exposes Role::Slider for keyboard and assistive step actions.
    pub fn pointer(&mut self, ui: &mut Controls, id: Id, phase: u8, x: f32, y: f32) -> bool {
        self.pointer_axis(ui, id, phase, x, y, 1., self.max)
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn pointer_axis(
        &mut self,
        ui: &mut Controls,
        id: Id,
        phase: u8,
        x: f32,
        y: f32,
        axis: f32,
        max: f32,
    ) -> bool {
        if phase == 1
            && !self.collapsed
            && ui
                .hit(id)
                .is_some_and(|h| h.state.enabled() && h.rect.contains(x, y))
        {
            ui.cancel_pointer();
            ui.focus = Some(id);
            self.drag = Some(x * axis - self.width.min(max));
        }
        let Some(dx) = self.drag else { return false };
        if phase != 3 {
            self.resize((x * axis - dx).min(max))
        }
        if phase >= 2 {
            self.drag = None
        }
        true
    }
    pub fn handle(&self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect, label: &str) {
        if self.collapsed {
            return;
        }
        ui.register(
            id,
            r,
            label,
            Role::Slider {
                min: self.min,
                max: self.max,
                value: self.width,
            },
        );
        let h = ui
            .hover_amount(id)
            .max(if self.drag.is_some() { 1. } else { 0. });
        p.round(
            rect(r.cx() - 2., r.cy() - 17. - 6. * h, 4., 34. + 12. * h),
            2.,
            mix(ui.theme.rail, ui.theme.accent, h),
        );
    }
}
impl Controls {
    /// Compact toolbar action with a spoken label and normal button semantics.
    pub fn icon_button(&mut self, p: &mut Canvas, id: Id, r: Rect, item: Item<'_>) {
        self.action_button(p, id, r, item, false, Some(false));
        self.hits.last_mut().unwrap().role = Role::Button;
    }
    /// Labelled navigation row, switching to an icon rail below 100px.
    pub fn navigation(&mut self, p: &mut Canvas, id: Id, r: Rect, item: Item<'_>, selected: bool) {
        self.register(id, r, item.label, Role::Choice(selected));
        let t = self.theme;
        let v = self
            .animate(
                id,
                8,
                if selected { 1. } else { 0. },
                Spring::new(520., 36.),
            )
            .clamp(0., 1.);
        let h = self.hover_amount(id);
        let narrow = r.w < 100.;
        let r = if self.moonrise() {
            let touch = self.stroke(id, self.feel.release);
            let row = r.inset(touch * 1.3).shift(0., touch);
            if v + h + touch > 0.001 {
                p.round(
                    row,
                    t.design.radius(13.),
                    mix(t.well, t.ink, 0.07 * v + 0.09 * h + 0.04 * touch),
                );
            }
            row
        } else {
            r
        };
        if !self.moonrise() && v + h > 0.001 {
            p.round(
                r,
                t.design.radius(14.),
                mix(
                    mix(t.well, t.face, h * 0.65),
                    mix(t.face, t.accent, 0.12),
                    v,
                ),
            );
        }
        self.animated_glyph(
            p,
            id,
            item.glyph,
            if narrow { r.cx() } else { r.x + 24. },
            r.cy(),
            18.,
            mix(t.secondary, t.accent, v),
        );
        if !narrow {
            p.text(
                item.label,
                r.x + 47.,
                r.cy(),
                t.design.label(),
                Label,
                mix(t.secondary, t.ink, v.max(h)),
            );
        }
    }
    /// A removable tag. The caller can wrap the next tag using the returned bounds.
    pub fn tag_chip(&mut self, p: &mut Canvas, id: Id, x: f32, y: f32, label: &str) -> Rect {
        let r = rect(x, y, p.width(label, 15., Label) + 47., 35.);
        self.register(id, r, &format!("Remove {label}"), Role::Button);
        let t = self.theme;
        let h = self.hover_amount(id);
        if self.moonrise() {
            let touch = self.stroke(id, self.feel.release);
            p.round(
                r.inset(1.2 * touch),
                17.5,
                mix(t.well, t.ink, 0.04 + 0.08 * h),
            );
        } else {
            p.round(r, 17.5, mix(t.face, t.accent, 0.07 + 0.12 * h));
        }
        p.text(label, x + 14., r.cy(), 15., Label, t.ink);
        for d in [-4., 4.] {
            p.line(
                &[(r.right() - 21., r.cy() - d), (r.right() - 13., r.cy() + d)],
                1.6,
                mix(t.secondary, t.ink, h),
            );
        }
        r
    }
}

/// One visible notice. `show` supersedes previous feedback, while `enqueue`
/// lets routine notices wait behind an action. Timed from the host frame clock.
#[derive(Default)]
pub struct Toast {
    cue: crate::Feedback,
    message: String,
    age: f32,
    elapsed: f32,
    action: Option<(Id, String)>,
    presented: Option<Id>,
    retired: Option<Id>,
    pending: std::collections::VecDeque<String>,
}
impl Toast {
    pub fn show(&mut self, message: &str, action: Option<(Id, &str)>) {
        self.show_with(
            if action.is_some() {
                crate::Feedback::Undo
            } else {
                crate::Feedback::Notice
            },
            message,
            action,
        );
    }
    pub fn show_with(&mut self, cue: crate::Feedback, message: &str, action: Option<(Id, &str)>) {
        self.clear();
        self.cue = cue;
        self.message.push_str(message);
        self.action = action.map(|(i, s)| (i, s.into()))
    }
    /// A confirmed save uses the same in-surface check as other successes.
    pub fn saved(&mut self, message: &str) {
        self.show_with(crate::Feedback::Success, message, None);
    }
    /// Queue a passive notice. Repeated notices do not reset the clock.
    /// Keep the latest three waiting messages. Actions never enter this queue.
    pub fn enqueue(&mut self, message: &str) {
        if message.is_empty()
            || self.message == message
            || self.pending.iter().any(|m| m == message)
        {
            return;
        }
        if self.message.is_empty() {
            self.show(message, None);
            return;
        }
        if self.pending.len() == 3 {
            self.pending.pop_front();
        }
        self.pending.push_back(message.into());
    }

    /// The action on screen. Check this when dispatching delayed events.
    pub fn action_id(&self) -> Option<Id> {
        self.presented
    }

    /// Visible message, including the full text when painting requires ellipsis.
    pub fn message(&self) -> Option<&str> {
        (!self.message.is_empty()).then_some(self.message.as_str())
    }

    /// Invalidate the current action and advance to the next passive notice.
    pub fn dismiss(&mut self) {
        if let Some(id) = self.presented.take() {
            self.retired = Some(id);
        }
        self.action = None;
        self.age = 0.;
        self.elapsed = 0.;
        self.cue = crate::Feedback::Notice;
        self.message = self.pending.pop_front().unwrap_or_default();
    }

    /// Drop all outstanding feedback when the originating context changes.
    pub fn clear(&mut self) {
        self.pending.clear();
        self.dismiss();
    }

    pub fn paint(&mut self, ui: &mut Controls, p: &mut Canvas, view: Rect, dt: f32) {
        let mut delta = dt.max(0.);
        loop {
            if let Some(id) = self.retired.take() {
                ui.retire_action(id);
            }
            if self.message.is_empty() {
                return;
            }
            // A focused action should still be there after the user has read
            // it. Keep the entrance clock independent so the motion can settle.
            let paused = self.presented.is_some_and(|id| {
                ui.hover == Some(id) || ui.focus == Some(id) || ui.pressed(id) || ui.dragging(id)
            });
            self.age += delta;
            if !paused {
                self.elapsed += delta;
            }
            let duration = if self.action.is_some() { 7. } else { 3.6 };
            if self.elapsed < duration {
                ui.moving |= !paused;
                break;
            }
            // A late frame after sleep may retire several stale notices.
            delta = self.elapsed - duration;
            self.dismiss();
        }
        let t = ui.theme;
        let extra = self
            .action
            .as_ref()
            .map_or(0., |(_, label)| p.width(label, 15., Label) + 24.)
            .min((view.w - 60.).max(0.));
        let width = (p.width(&self.message, 15., Label) + 66. + extra).min(view.w);
        let offset = if ui.reduced {
            0.
        } else {
            14. * (1. - (self.age * 4.8).min(1.)).powi(3)
        };
        let r = rect(
            view.cx() - width / 2.,
            view.bottom() - 60. + offset,
            width,
            46.,
        );
        let opacity = if ui.moonrise() && !ui.reduced {
            let duration = if self.action.is_some() { 7. } else { 3.6 };
            (self.age.min(duration - self.elapsed) / 0.14).clamp(0., 1.)
        } else {
            1.
        };
        p.reveal_popup(r, opacity, |p| {
            if ui.moonrise() {
                crate::moonrise::surface(p, r, r.h / 2., t, offset / 14., 0.95);
            } else {
                p.surface(r, 20., t.face, t, Layer::Popup);
            }
            ui.feedback_mark(
                p,
                rect(r.x + 9., r.cy() - 16., 32., 32.),
                self.cue,
                self.age,
            );
            let text =
                crate::inspector::fit(p, &self.message, (width - 64. - extra).max(0.), 15., Label);
            p.text(&text, r.x + 46., r.cy(), 15., Label, t.ink);
            if let Some((id, label)) = &self.action {
                let action = rect(r.right() - extra - 9., r.y, extra, r.h);
                self.presented = Some(*id);
                ui.register(*id, action, label, Role::Button);
                ui.describe(*id, &self.message);
                let (action, text) = if ui.moonrise() && extra >= 15. {
                    let touch = ui.stroke(*id, ui.feel.release);
                    let face = action.inset(5. + 1.6 * touch).shift(0., touch * 0.8);
                    p.round(
                        face,
                        face.h / 2.,
                        mix(t.ink, t.accent, ui.hover_amount(*id) * 0.10),
                    );
                    (face, t.paper)
                } else {
                    let ink = mix(t.face, t.accent, 0.12 + 0.12 * ui.hover_amount(*id));
                    p.round(action.inset(6.), t.design.radius(12.), ink);
                    (action, mix(t.accent, t.ink, ui.hover_amount(*id)))
                };
                let shown = crate::inspector::fit(p, label, (extra - 18.).max(0.), 15., Label);
                p.center(&shown, action, 15., Label, text);
            }
        });
    }
}

/// Numeric editor that preserves invalid drafts. The host can route arrow keys
/// to step while focused. Use value() to gate commits.
pub struct IntegerField {
    pub text: crate::TextField,
    range: std::ops::RangeInclusive<u32>,
}
impl IntegerField {
    pub fn new(value: u32, range: std::ops::RangeInclusive<u32>) -> Self {
        assert!(!range.is_empty());
        Self {
            text: crate::TextField::new(&value.to_string(), 10),
            range,
        }
    }
    pub fn value(&self) -> Option<u32> {
        let s = self.text.value();
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse().ok().filter(|n| self.range.contains(n))
    }
    pub fn step(&mut self, by: i32) {
        let n = self.value().map_or(*self.range.start(), |n| {
            n.saturating_add_signed(by)
                .clamp(*self.range.start(), *self.range.end())
        });
        self.text = crate::TextField::new(&n.to_string(), 10);
        self.text.select(0, usize::MAX)
    }
    pub fn show(&mut self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect, prompt: Item<'_>) {
        let state = if self.value().is_some() {
            crate::ControlState::Ready
        } else {
            crate::ControlState::Invalid
        };
        ui.with_state(state, |ui| {
            ui.text_input(p, id, r, prompt, &mut self.text, false)
        })
    }
}

/// A keyboard binding distinguishes keypad digits from the main row.
/// Pass the platform's key location when recording or matching a binding.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hotkey {
    pub key: char,
    pub shift: bool,
    pub primary: bool,
    pub keypad: bool,
}
impl Hotkey {
    pub fn capture(
        key: char,
        shift: bool,
        primary: bool,
        keypad: bool,
        reserved: &[Self],
    ) -> Option<Self> {
        let binding = Self {
            key: key.to_ascii_uppercase(),
            shift,
            primary,
            keypad,
        };
        (key.is_ascii_alphanumeric()
            && (!keypad || key.is_ascii_digit())
            && !reserved.contains(&binding))
        .then_some(binding)
    }
    pub fn label(self) -> String {
        format!(
            "{}{}{}{}",
            if self.primary { "Ctrl + " } else { "" },
            if self.shift { "Shift + " } else { "" },
            if self.keypad { "Num " } else { "" },
            self.key
        )
    }
}
impl Controls {
    /// Inline disclosure with cancel and confirm actions. Reserve three IDs in
    /// that order (trigger, cancel, confirm). The host owns the open state and
    /// applies the action only on confirmation. Recommended size 240 × 98.
    pub fn action_popover(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        trigger: Item<'_>,
        action: Item<'_>,
        open: bool,
    ) {
        let t = self.theme;
        let head = rect(r.x, r.y, r.w, r.h * (45. / 98.));
        let actions = rect(r.x, r.y + r.h * (55. / 98.), r.w, r.h * (43. / 98.));
        if !self.couture() {
            self.disclosure(p, id, head, trigger.label, open);
            if open {
                let cancel = actions.column(0, 2, 8.);
                let face = self.keycap(p, id + 1, cancel, "Cancel", false, self.feel.release);
                let size =
                    16_f32.min(16. * (cancel.w - 12.) / p.width("Cancel", 16., Label).max(1.));
                p.center("Cancel", face, size, Label, t.ink);
                self.button(p, id + 2, actions.column(1, 2, 8.), action.label);
            }
            return;
        }

        self.register(id, head, trigger.label, Role::Dropdown(open));
        self.moonrise_focus(id, head, 11.);
        let over = self.hover_amount(id);
        let press = self.stroke(id, self.feel.release);
        let turn = self
            .animate(id, 2, u8::from(open) as f32, Spring::new(1089., 66.))
            .clamp(0., 1.);
        let inset = if self.reduced { 0. } else { press };
        let face = mix(t.well, t.ink, 0.045 * over + 0.05 * press);
        let accent = crate::tokens::readable(t.accent, face, crate::tokens::CONTROL_CONTRAST);
        p.round(head.inset(inset), t.design.radius(11.), face);
        let x = head.right() - 21.;
        let y = head.cy();
        let d = 2.4 * (1. - 2. * turn);
        p.line(
            &[(x - 5., y - d), (x, y + d), (x + 5., y - d)],
            1.8,
            mix(t.secondary, t.ink, turn),
        );
        p.moonrise_glyph(
            trigger.glyph,
            head.x + 23.,
            y,
            18. - inset,
            mix(t.secondary, accent, turn.max(over)),
        );
        let size = t.design.label();
        let label = crate::inspector::fit(p, trigger.label, head.w - 80., size, Label);
        p.text(&label, head.x + 42., y, size, Label, t.ink);
        if !open {
            return;
        }
        p.reveal_popup(actions, (turn * 1.65).min(1.), |p| {
            // Give longer commands room for the icon without crowding Cancel.
            let with_icon = p.width(action.label, size, Label) + (actions.h * 0.56).min(36.) + 30.;
            let primary_width = (r.w * 0.5).max(with_icon).min((r.w - 8.) * 0.64);
            let primary = rect(
                r.right() - primary_width,
                actions.y,
                primary_width,
                actions.h,
            );
            let cancel = rect(r.x, actions.y, r.w - primary_width - 8., actions.h);
            self.register(id + 1, cancel, "Cancel", Role::Button);
            self.moonrise_focus(id + 1, cancel, 10.);
            let hover = self.hover_amount(id + 1);
            let contact = self.stroke(id + 1, self.feel.release);
            p.round(
                cancel,
                t.design.radius(10.),
                mix(t.paper, t.well, hover.max(contact)),
            );
            let text = crate::inspector::fit(p, "Cancel", cancel.w - 6., size, Label);
            p.center(
                &text,
                cancel,
                size,
                Label,
                mix(t.secondary, t.ink, hover.max(contact)),
            );
            if primary.w >= with_icon.max(100.) && primary.h >= 36. {
                self.action_button(p, id + 2, primary, action, true, None);
            } else {
                self.register(id + 2, primary, action.label, Role::Button);
                self.moonrise_focus(id + 2, primary, 0.);
                let hover = self.hover_amount(id + 2);
                let press = self.stroke(id + 2, self.feel.release);
                p.round(
                    primary,
                    0.,
                    mix(t.ink, t.paper, 0.04 * hover + 0.08 * press),
                );
                let text = crate::inspector::fit(p, action.label, primary.w - 10., size, Label);
                p.center(&text, primary, size, Label, t.paper);
            }
            if action.glyph == crate::Glyph::Remove {
                self.hits.last_mut().unwrap().state = crate::ControlState::Destructive;
            }
        });
    }

    /// A vertical popup with one action per row. Give the first item an ID
    /// and reserve the following IDs for the rest. Isolate input with Overlays.
    pub fn action_menu(&mut self, p: &mut Canvas, first: Id, r: Rect, items: &[Item<'_>]) {
        if items.is_empty() {
            return;
        }
        let t = self.theme;
        if self.couture() {
            p.round(r, t.design.radius(15.), t.well);
        } else if self.moonrise() {
            let hover = self.hover.and_then(|id| id.checked_sub(first));
            let inside = hover.is_some_and(|i| (i as usize) < items.len());
            let light = self.animate(first, 19, u8::from(inside) as f32, self.feel.glide);
            crate::moonrise::surface(p, r, 22., t, light * 0.5, 0.95);
        } else {
            p.surface(r, 22., t.well, t, Layer::Popup);
        }
        let pitch = (r.h - 20.) / items.len() as f32;
        for (i, &item) in items.iter().enumerate() {
            let row = rect(
                r.x + 10.,
                r.y + 12. + pitch * i as f32,
                r.w - 20.,
                pitch - 4.,
            );
            if self.couture() {
                let id = first + i as Id;
                self.register(id, row, item.label, Role::Button);
                self.couture_menu_row(p, id, row, item, "", false);
                continue;
            }
            self.navigation(p, first + i as Id, row, item, false);
            self.hits.last_mut().unwrap().role = Role::Button;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn popover_exposes_actions_only_while_open() {
        let mut ui = Controls::default();
        let mut image = crate::Surface::new(260, 120).unwrap();
        let mut p = Canvas {
            pixels: &mut image,
            fonts: &crate::Fonts::default(),
            scale: 1.,
        };
        for couture in [false, true] {
            ui.set_couture(couture);
            for reduced in [false, true] {
                ui.reduced = reduced;
                for open in [false, true, false] {
                    ui.begin(1. / 60.);
                    ui.action_popover(
                        &mut p,
                        10,
                        rect(10., 10., 240., 98.),
                        Item::new("Remove from list", crate::Glyph::Remove),
                        Item::new("Remove", crate::Glyph::Remove),
                        open,
                    );
                    ui.finish(&mut p);
                    assert_eq!(ui.hit(10).unwrap().role, Role::Dropdown(open));
                    assert_eq!(ui.hit(11).is_some(), open);
                    assert_eq!(ui.hit(12).is_some(), open);
                    if open {
                        let cancel = ui.hit(11).unwrap();
                        let confirm = ui.hit(12).unwrap();
                        assert!(cancel.rect.right() < confirm.rect.x);
                        assert_eq!(confirm.label, "Remove");
                        if couture {
                            assert_eq!(confirm.state, crate::ControlState::Destructive);
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn groups_and_branches() {
        let mut h = History::new(0, 2);
        for i in 1..10 {
            h.set(i, Some(3))
        }
        h.end_group();
        h.set(10, Some(3));
        h.set(11, None);
        assert!(h.undo() && h.undo() && !h.undo());
        assert_eq!(*h.value(), 9);
        assert!(h.redo());
        h.set(22, None);
        assert!(!h.redo());
    }
}
