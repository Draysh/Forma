//! Small WebAssembly ABI. The browser owns event delivery and document semantics.
use super::*;
use std::cell::RefCell;
use std::fmt::Write;
thread_local! {
    static EDIT:RefCell<[u8;256]>=const{RefCell::new([0;256])};
    static APP:RefCell<Studio>=RefCell::new(Studio::default());
    static META:RefCell<String>=const{RefCell::new(String::new())};
}
fn app<T>(f: impl FnOnce(&mut Studio) -> T) -> T {
    APP.with_borrow_mut(f)
}

#[no_mangle]
pub extern "C" fn resize(w: f32, dpr: f32, reduce: u32, h: f32) {
    app(|s| {
        s.set_os_reduce(reduce != 0);
        s.resize_viewport(w, h, dpr)
    })
}
#[no_mangle]
pub extern "C" fn clock(now: f64) {
    app(|s| s.sync_clock(now))
}
#[no_mangle]
pub extern "C" fn digit(key: u8, now: f64) {
    app(|s| {
        if let Some(action) = s.ui.wheel_digit(key, now) {
            s.apply(action)
        }
    })
}
#[no_mangle]
pub extern "C" fn frame(dt: f32) -> u32 {
    app(|s| s.render(dt) as u32)
}
#[no_mangle]
pub extern "C" fn bitmap() -> *const u8 {
    app(|s| s.image.data().as_ptr())
}
#[no_mangle]
pub extern "C" fn measure(which: u32) -> f32 {
    app(|s| match which {
        0 => s.image.width() as f32,
        1 => s.image.height() as f32,
        2 => s.layout.height,
        3 => s.scroll.take().unwrap_or(-1.),
        4 => s.ui.reduced as u32 as f32,
        5 => s.timeout(),
        6 => s.copy.as_ref().map_or(0, |t| t.len()) as f32,
        7 => s.light as u32 as f32,
        8 => s.layout.width,
        9 => {
            if s.components.moonrise.visible {
                110.
            } else if s.reel.room.visible {
                109.
            } else if s.reel.visible {
                107.
            } else if s.components.postcards.visible {
                106.
            } else if s.nightfall.visible {
                105.
            } else if s.designer.visible && s.designer.system {
                108.
            } else if s.designer.visible {
                104.
            } else if s.components.accent.visible {
                103.
            } else if s.quiet.visible {
                102.
            } else if s.focus.visible {
                101.
            } else if s.volume.is_some() {
                100.
            } else if s.components.library.visible {
                5. + s.components.library.section as f32
            } else if s.components.visible {
                4.
            } else if s.materials && s.study.isolated {
                3.
            } else if s.materials {
                2.
            } else {
                s.keyboard as u32 as f32
            }
        }
        10 => s.ui.focus.unwrap_or(0) as f32,
        11 if s.components.moonrise.visible && s.components.moonrise.menu => {
            moonrise::ACCENT as f32
        }
        11 => s.components.menu.unwrap_or(0) as f32,
        12 => s
            .nightfall
            .overlay
            .top()
            .or(s.components.library.overlay)
            .unwrap_or(0) as f32,
        13 => s.ui.theme.glass as u32 as f32,
        14 => s.ui.theme.liquid as u32 as f32,
        18 => materials::FINISHES
            .iter()
            .position(|f| *f == s.ui.finish)
            .unwrap() as f32,
        19 => s.color as f32,
        21..=25 => s.design_choice(which - 21) as f32,
        26 => s.components.accent.moon,
        27 => s.components.accent.lit as u32 as f32,
        28 => s.components.effects() as f32,
        29 => {
            (s.reel.visible && s.ui.hover.is_some_and(|id| s.reel.tracks_hover(id))) as u32 as f32
        }
        20 => s
            .components
            .postcards
            .overlay
            .top()
            .or(s.reel.room.overlay.top())
            .unwrap_or(0) as f32,
        17 => s.custom.map_or(-1., |c| c as f32),
        16 => s.commands_open() as u32 as f32,
        15 => s.volume.map_or(-1., |v| v.output() as f32),
        _ => 0.,
    })
}
#[no_mangle]
pub extern "C" fn clipboard() -> *const u8 {
    app(|s| s.copy.as_ref().unwrap().as_ptr())
}
#[no_mangle]
pub extern "C" fn event(kind: u32, id: Id, x: f32, y: f32) {
    app(|s| {
        // A preview belongs to its route. Hosts can reuse the same module
        // for a full workspace and request another tile with event 33.
        if matches!(kind, 13 | 39) && s.tile.take().is_some() {
            s.transparent_tile = false;
            s.dirty = true;
        }
        if kind == 13 {
            s.dismiss_commands();
            // Hosts opt in explicitly. Existing ABI callers keep their presentation.
            if y == 1. && matches!(id, 100..=102 | 105..=107 | 109) {
                s.ui.set_couture(true);
                s.dirty = true;
            }
        }
        match kind {
            0..=3 => s.pointer(kind as u8, x, y),
            4 => s.key(id, true),
            5 => s.key(id, false),
            6 => s.ui.focus = (id != 0).then_some(id),
            7 => s.apply(Action::Activate(id)),
            8 => s.apply(Action::Set(id, x)),
            9 => s.cancel(),
            34 => s.focus_lost(),
            35 => s.ui.cancel_key(id),
            36 if s.ui.hit(id).is_some_and(|h| {
                h.state.enabled()
                    && !matches!(
                        h.role,
                        Role::Text | Role::Slider { .. } | Role::Wheel { .. }
                    )
            }) =>
            {
                s.apply(Action::Activate(id));
            }
            37 => {
                if let Some(action) = s.ui.range_value(id, x.into()) {
                    s.apply(action);
                }
            }
            10 => {
                s.copy = None;
                s.copied(id != 0)
            }
            11 => {
                s.playing = false;
                s.focus_lost();
                if s.reel.room.cinema {
                    s.reel.pause()
                }
            }
            12 => s.copy = None,
            14 => {
                s.menu_key(x as i32);
            }
            15 => s.submit_field(id),
            18 => s.set_glass(id != 0),
            19 => s.set_liquid(id != 0),
            17 => {
                s.components.library.step_number(id, x > 0.);
            }
            16 => s.components.library.viewport = Some((x, y)),
            20 => {
                if let Some(a) = s.ui.scroll_wheel(id, x) {
                    s.apply(a)
                }
            }
            21 => {
                if let Some(a) = s.ui.step(id, x as i32) {
                    s.apply(a)
                }
            }
            33 => {
                s.transparent_tile = x != 0.;
                s.preview(id as usize);
            }
            32 if id < 5 => s.set_design_choice(id, x as u32),
            39 if x == 1. => s.show_couture_library(id as usize),
            39 => s.show_moonrise_library(id as usize),
            38 => s.moonrise_system_light(id != 0),
            13 if id == 110 => s.show_moonrise(),
            13 if id == 109 && x == 1. => s.show_player(),
            13 if id == 109 => s.show_cutroom(),
            13 if id == 108 => s.show_system(),
            31 => s.reel.notify("Audio output unavailable"),
            30 => s.reel.modifiers(x != 0., y != 0.),
            22 => s.toggle_commands(),
            23 => s.command_step(x as i32),
            24 => s.command_wheel(x),
            25 if id <= 0xffffff => s.set_ink(id),
            26 if id < 3 => {
                s.ui.finish_as(materials::FINISHES[id as usize]);
                if x != 0. && s.tile == Some(2) && s.components.accent.visible {
                    s.components.accent.preview_response();
                }
            }
            27 if id < PALETTE.len() as Id => s.choose_preset(id as usize),
            28 if (id != 0) != s.light => s.apply(Action::Activate(id::THEME)),
            29 => {
                s.scene_shortcut('s', false);
            }
            13 if id == 107 => s.show_reel(),
            13 if id == 106 => s.show_postcards(),
            13 if id == 105 => s.show_nightfall(),
            13 if id == 104 => s.show_designer(),
            13 if id == 103 => s.show_accent(),
            13 if id == 102 => s.show_quiet(),
            13 if id == 101 => s.show_focus(),
            13 if id == 100 => s.show_volume(100),
            13 if id >= 5 => s.show_library((id - 5) as usize),
            13 if id == 4 => s.show_components(),
            13 if id == 3 => s.show_comparison(true),
            13 if id == 2 => s.show_materials(),
            13 => s.show_keyboard(id != 0),
            _ => {}
        }
    })
}
#[no_mangle]
pub extern "C" fn snapshot() -> u64 {
    app(|s| s.nightfall.snapshot())
}
#[no_mangle]
pub extern "C" fn restore_snapshot(bits: u64) -> bool {
    app(|s| s.nightfall.restore(bits))
}
#[no_mangle]
pub extern "C" fn scroll_layers(x: f32, y: f32, by: f32) -> f32 {
    app(|s| s.scroll_layers(x, y, by))
}
#[no_mangle]
pub extern "C" fn describe() -> *const u8 {
    META.with_borrow_mut(|text| {
        text.clear();
        app(|s| {
            for h in &s.ui.hits {
                let r = h.rect;
                let suffix = match h.state {
                    ControlState::Ready => "",
                    ControlState::Disabled => ":Disabled",
                    ControlState::Loading => ":Loading",
                    ControlState::ReadOnly => ":ReadOnly",
                    ControlState::Invalid => ":Invalid",
                    ControlState::Destructive => ":Destructive",
                };
                let (role, v, lo, hi) = match h.role {
                    Role::Text => {
                        let field = s.components.field(h.id).unwrap();
                        let (anchor, caret) = field.anchor_and_caret();
                        writeln!(
                            text,
                            "{}|text{suffix}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                            h.id,
                            h.label,
                            r.x,
                            r.y,
                            r.w,
                            r.h,
                            field.limit(),
                            anchor,
                            caret,
                            field.value()
                        )
                        .unwrap();
                        continue;
                    }
                    Role::Checkbox(b) => ("checkbox", b as u32 as f32, 0., 1.),
                    Role::Dropdown(b) => ("dropdown", b as u32 as f32, 0., 1.),
                    Role::Button => ("button", 0., 0., 0.),
                    Role::Toggle(b) => ("switch", b as u32 as f32, 0., 1.),
                    Role::Choice(b) => ("choice", b as u32 as f32, 0., 1.),
                    Role::Wheel { count, value } => ("wheel", value as f32, 0., (count - 1) as f32),
                    Role::Slider { min, max, value } => ("slider", value, min, max),
                };
                write!(
                    text,
                    "{}|{role}{suffix}|{}|{}|{}|{}|{}|{v}|{lo}|{hi}",
                    h.id,
                    h.label.replace('|', "∣"),
                    r.x,
                    r.y,
                    r.w,
                    r.h
                )
                .unwrap();
                if let Some(step) = s.ui.slider_step(h.id) {
                    write!(text, "|step={step}|pageSteps={}", s.ui.page_steps(h.id)).unwrap();
                }
                if let Some(option) = s.ui.command_option(h.id) {
                    write!(
                        text,
                        "|option={}/{}/{}",
                        option.position, option.total, option.key
                    )
                    .unwrap();
                }
                if let Some(detail) = s.ui.description(h.id) {
                    write!(text, "|{}", detail.replace(['|', '\n', '\r'], " ")).unwrap();
                }
                text.push('\n');
            }
        });
        text.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn meta_len() -> usize {
    META.with_borrow(String::len)
}
#[no_mangle]
pub extern "C" fn shortcut(ascii: u32) -> Id {
    char::from_u32(ascii)
        .and_then(|ch| {
            KEYS.iter()
                .position(|k| k.starts_with(ch.to_ascii_uppercase()))
        })
        .map_or(0, |i| KEY + i as u32)
}

// Browser input methods deliver a bounded UTF-8 snapshot and character offsets.
// Text lives in the same model used by the desktop adapter.
#[no_mangle]
pub extern "C" fn edit_buffer() -> *mut u8 {
    EDIT.with_borrow_mut(|b| b.as_mut_ptr())
}
#[no_mangle]
pub extern "C" fn edit(id: Id, len: usize, anchor: usize, caret: usize) {
    EDIT.with_borrow(|buf| {
        let Some(text) = buf.get(..len).and_then(|b| std::str::from_utf8(b).ok()) else {
            return;
        };
        app(|s| {
            if let Some(field) = s.components.field(id) {
                if text != field.value() {
                    field.select(0, usize::MAX);
                    field.replace(text);
                }
                field.select(anchor, caret);
            }
        })
    })
}

#[no_mangle]
pub extern "C" fn preedit(id: Id, len: usize) {
    EDIT.with_borrow(|buf| {
        if let Some(text) = buf.get(..len).and_then(|b| std::str::from_utf8(b).ok()) {
            app(|s| {
                if let Some(field) = s.components.field(id) {
                    field.preedit(text, None)
                }
            });
        }
    });
}

#[no_mangle]
pub extern "C" fn postcard_key(code: u32, primary: bool, shift: bool, keypad: bool) -> bool {
    app(|s| char::from_u32(code).is_some_and(|k| s.postcard_key(k, primary, shift, keypad)))
}
#[no_mangle]
pub extern "C" fn postcard_context(x: f32, y: f32) -> bool {
    app(|s| s.context(x, y))
}
thread_local! {static IMPORT:RefCell<[u8;8192]>=const{RefCell::new([0;8192])};}
#[no_mangle]
pub extern "C" fn import_ptr() -> *mut u8 {
    IMPORT.with_borrow_mut(|b| b.as_mut_ptr())
}
#[no_mangle]
pub extern "C" fn moonrise_restore(len: usize) -> bool {
    IMPORT.with_borrow(|buf| {
        buf.get(..len)
            .and_then(|b| std::str::from_utf8(b).ok())
            .is_some_and(|text| app(|s| s.components.moonrise.restore(text)))
    })
}
// A null pointer means no change. An empty string clears the saved default.
#[no_mangle]
pub extern "C" fn moonrise_save() -> *const u8 {
    let Some(data) = app(|s| s.components.moonrise.save.take()) else {
        return std::ptr::null();
    };
    META.with_borrow_mut(|text| {
        *text = data;
        text.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn import_preset(len: usize) -> bool {
    app(|s| {
        s.components.postcards.visible
            && IMPORT.with_borrow(|b| {
                s.components
                    .postcards
                    .import(b.get(..len).unwrap_or_default())
            })
    })
}
#[no_mangle]
pub extern "C" fn file_request() -> u32 {
    app(|s| {
        let a = &mut s.components.postcards;
        if s.components.moonrise.export.is_some() {
            5
        } else if s.reel.output.is_some() {
            4
        } else if std::mem::take(&mut a.open) {
            1
        } else if let Some((name, _)) = &a.output {
            if name.ends_with(".png") {
                3
            } else {
                2
            }
        } else {
            0
        }
    })
}
#[no_mangle]
pub extern "C" fn file_data(index: u32) -> usize {
    app(|s| {
        let output = s
            .components
            .moonrise
            .export
            .as_ref()
            .map(|json| ("Moonrise.json", json.as_bytes()))
            .or_else(|| {
                s.components
                    .postcards
                    .output
                    .as_ref()
                    .or(s.reel.output.as_ref())
                    .map(|(name, data)| (name.as_str(), data.as_slice()))
            });
        output.map_or(0, |(name, data)| match index {
            0 => name.as_ptr() as usize,
            1 => name.len(),
            2 => data.as_ptr() as usize,
            _ => data.len(),
        })
    })
}
#[no_mangle]
pub extern "C" fn file_result(ok: bool) {
    app(|s| {
        let a = &mut s.components.postcards;
        if s.components.moonrise.visible {
            s.components.moonrise.export = None;
            if !ok {
                s.copied(false);
            }
            return;
        }
        if s.reel.output.take().is_some() {
            s.reel.export_result(
                ok,
                if ok {
                    "Download requested"
                } else {
                    "File unavailable"
                },
            );
            return;
        }
        a.output = None;
        a.notify(if ok {
            "Download requested"
        } else {
            "File unavailable"
        });
    })
}

#[no_mangle]
pub extern "C" fn reel_key(code: u32, primary: bool, shift: bool) -> bool {
    app(|s| char::from_u32(code).is_some_and(|k| s.reel_key(k, primary, shift)))
}
#[no_mangle]
pub extern "C" fn reel_audio(slot: u32) -> usize {
    app(|s| {
        let a = &mut s.reel;
        if !a.visible || !a.transport.playing {
            return 0;
        }
        match slot {
            0 => a.revision as usize,
            1 => a.pcm().as_ptr() as usize,
            2 => a.pcm().len(),
            3 => a.position(),
            4 => a.transport.looping as usize,
            5 => reel::RATE as usize,
            _ => 0,
        }
    })
}

// Layout preferences travel as bounded UTF-8. Reuse the edit and metadata
// buffers synchronously, exactly as with the accessibility snapshot.
#[no_mangle]
pub extern "C" fn workspace_layout() -> *const u8 {
    META.with_borrow_mut(|text| {
        *text = app(|s| s.reel.room.snapshot());
        text.as_ptr()
    })
}
#[no_mangle]
pub extern "C" fn workspace_restore(len: usize) -> bool {
    EDIT.with_borrow(|buf| {
        buf.get(..len)
            .and_then(|b| std::str::from_utf8(b).ok())
            .is_some_and(|text| app(|s| s.reel.room.restore(text)))
    })
}
