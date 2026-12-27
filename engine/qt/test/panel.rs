//! Test fixture for the generic Qt host. All item state lives in Rust.
use forma_engine::{
    rect, rgb, Action, Appearance, Canvas, Controls, Finish, Fonts, Glyph, Item, Material, Role,
    Surface, TextField, Volume,
};
use std::num::NonZeroU16;
pub struct Panel {
    ui: Controls,
    fonts: Fonts,
    buffer: Surface,
    volume: Volume,
    name: TextField,
    wheel: f32,
}
#[repr(C)]
pub struct Frame {
    pixels: *const u8,
    moving: bool,
}
#[no_mangle]
pub extern "C" fn panel_new() -> *mut Panel {
    let mut ui = Controls::default();
    Appearance::from_ink(0xada7ff, Material::Liquid, Finish::Balanced).apply(&mut ui, false);
    Box::into_raw(Box::new(Panel {
        ui,
        fonts: Fonts::default(),
        buffer: Surface::new(1, 1).unwrap(),
        volume: Volume::new(NonZeroU16::new(200).unwrap(), 100),
        name: TextField::new("", 64),
        wheel: 0.,
    }))
}
// This test binary passes only live handles on the GUI thread. It releases
// each handle after the item and its timer have been destroyed.
#[no_mangle]
pub unsafe extern "C" fn panel_drop(p: *mut Panel) {
    drop(Box::from_raw(p))
}
#[no_mangle]
pub extern "C" fn panel_render(s: &mut Panel, w: u32, h: u32, scale: f32, dt: f32) -> Frame {
    if s.buffer.width() != w || s.buffer.height() != h {
        let Some(buffer) = Surface::new(w, h) else {
            return Frame {
                pixels: std::ptr::null(),
                moving: false,
            };
        };
        s.buffer = buffer;
    }
    s.ui.begin(dt);
    s.buffer.fill(rgb(s.ui.theme.paper));
    let mut p = Canvas {
        pixels: &mut s.buffer,
        scale,
        fonts: &s.fonts,
    };
    if w as f32 / scale > 92. && h as f32 / scale >= 112. {
        s.ui.volume(
            &mut p,
            1,
            rect(
                18.,
                if h as f32 / scale >= 185. {
                    12.
                } else {
                    (h as f32 / scale - 104.) * 0.5
                },
                w as f32 / scale - 36.,
                104.,
            ),
            s.volume,
        );
    }
    if w as f32 / scale > 160. && h as f32 / scale >= 185. {
        s.ui.text_input(
            &mut p,
            3,
            rect(18., 128., w as f32 / scale - 36., 46.),
            Item::new("Clip name", Glyph::Pencil),
            &mut s.name,
            false,
        );
    } else if s.ui.focus == Some(3) {
        s.ui.focus = None;
        s.name.cancel_preedit();
    }
    s.ui.finish(&mut p);
    Frame {
        pixels: s.buffer.data().as_ptr(),
        moving: s.ui.moving,
    }
}
#[no_mangle]
pub extern "C" fn panel_value(s: &Panel) -> u16 {
    s.volume.output()
}
#[no_mangle]
pub extern "C" fn panel_event(s: &mut Panel, kind: u32, x: f32, y: f32, delta: f32) -> bool {
    let ui = &mut s.ui;
    let action = match kind {
        0..=2 => {
            let action = ui.pointer(kind as u8, x, y);
            if ui.dragging(3) {
                if let Some(h) = ui.hit(3) {
                    s.name.select_at(x - h.rect.x, kind != 1);
                    ui.focus = Some(3)
                }
            }
            action
        }
        3 => {
            ui.cancel_pointer();
            None
        }
        4 | 5 | 12 | 13 => {
            let reverse = matches!(kind, 5 | 13);
            if kind >= 12 {
                ui.focus = None;
            }
            if !ui.tab_within(reverse) {
                return false;
            }
            None
        }
        6 | 7 => {
            let Some(id) = ui.focus else { return false };
            ui.key(id, kind == 6)
        }
        8 => ui.focus.and_then(|id| ui.step(id, delta as i32)),
        9 => {
            if !ui.hit(1).is_some_and(|h| h.rect.contains(x, y)) {
                return false;
            }
            if s.wheel * delta < 0. {
                s.wheel = 0.;
            }
            s.wheel += delta;
            let steps = s.wheel.trunc();
            s.wheel -= steps;
            ui.step(1, steps as i32)
        }
        10 | 11 => {
            ui.cancel();
            ui.focus = None;
            s.wheel = 0.;
            None
        }
        _ => return false,
    };
    if ui.focus != Some(3) {
        s.name.cancel_preedit()
    }
    if let Some(a) = action {
        s.volume.apply(1, a);
    } else if kind == 8 {
        return false;
    }
    true
}

// Borrowed until the next mutation. Qt snapshots these on the GUI thread.
#[repr(C)]
pub struct Meta {
    id: u32,
    role: u32,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    min: f32,
    max: f32,
    value: f32,
    focused: bool,
    enabled: bool,
    anchor: u32,
    caret: u32,
    caret_x: f32,
    label: *const u8,
    label_len: usize,
    text: *const u8,
    text_len: usize,
    stops: *const f32,
    stops_len: usize,
}
#[no_mangle]
pub extern "C" fn panel_control(s: &Panel, index: usize, out: &mut Meta) -> bool {
    let Some(h) = s.ui.hits.get(index) else {
        return false;
    };
    let (role, min, max, value) = match h.role {
        Role::Slider { min, max, value } => (0, min, max, value),
        Role::Toggle(on) => (1, 0., 1., on as u8 as f32),
        Role::Text => (2, 0., 0., 0.),
        _ => return false,
    };
    let (a, c) = s.name.anchor_and_caret();
    let text = s.name.value();
    let stops = s.name.caret_stops();
    *out = Meta {
        id: h.id,
        role,
        x: h.rect.x,
        y: h.rect.y,
        w: h.rect.w,
        h: h.rect.h,
        min,
        max,
        value,
        focused: s.ui.focus == Some(h.id),
        enabled: h.state.enabled(),
        anchor: a as u32,
        caret: c as u32,
        caret_x: s.name.caret_x(),
        label: h.label.as_ptr(),
        label_len: h.label.len(),
        text: text.as_ptr(),
        text_len: text.len(),
        stops: stops.as_ptr(),
        stops_len: stops.len(),
    };
    true
}
// Operations correspond to FormaItem::Edit. Offsets here are Unicode scalars.
#[no_mangle]
pub unsafe extern "C" fn panel_edit(
    s: &mut Panel,
    id: u32,
    op: u32,
    a: i32,
    b: i32,
    bytes: *const u8,
    n: usize,
) -> bool {
    if !s.ui.hit(id).is_some_and(|h| h.state.enabled()) {
        return false;
    }
    let Ok(text) = std::str::from_utf8(std::slice::from_raw_parts(bytes, n)) else {
        return false;
    };
    let start = a.max(0) as usize;
    let end = b.max(0) as usize;
    match op {
        0 => {
            s.ui.focus = Some(id);
            if id != 3 {
                s.name.cancel_preedit()
            }
        }
        1 => return s.volume.apply(1, Action::Activate(id)),
        2 => return s.volume.apply(1, Action::Set(id, a as f32)),
        _ if id != 3 => return false,
        3 => s.name.select(start, end),
        4 => {
            s.name.select(start, end);
            s.name.commit(text)
        }
        5 => {
            let offset = text
                .char_indices()
                .nth(start)
                .map_or(text.len(), |(i, _)| i);
            s.name.preedit(text, Some((offset, offset)))
        }
        6 => s.name.jump(a, b != 0),
        7 => s.name.delete(a != 0),
        _ => return false,
    }
    true
}
