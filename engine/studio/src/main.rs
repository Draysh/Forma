mod accessibility;
mod moonrise_host;
mod output;
mod preferences;
mod timing;
use accesskit_winit::{Adapter, Event as AccessEvent, WindowEvent as AccessWindowEvent};
use forma_engine::Role;
use forma_studio::{id, Studio, KEYS};
use softbuffer::{Context, Surface};
use std::{
    num::NonZeroU32,
    rc::Rc,
    time::{Duration, Instant},
};
use winit::event_loop::EventLoopProxy;
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, MouseScrollDelta, StartCause, WindowEvent},
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    keyboard::{Key, NamedKey},
    window::{CursorIcon, Window, WindowId},
};

struct Desktop {
    proxy: Option<EventLoopProxy<AccessEvent>>,
    adapter: Option<Adapter>,
    window: Option<Rc<Window>>,
    surface: Option<Surface<Rc<Window>, Rc<Window>>>,
    studio: Studio,
    output: output::Output,
    ime: Option<u32>,
    clipboard: Option<arboard::Clipboard>,
    mouse: (f32, f32),
    shift: bool,
    command: bool,
    offset: f32,
    epoch: Instant,
    last: Instant,
    animating: bool,
    wake: Option<Instant>,
    smoke: bool,
    timing: Option<timing::Timing>,
    prefs: preferences::Preferences,
}
fn launch(args: &[&str], load_profile: fn(&mut Studio)) -> Studio {
    let has = |flag| args.contains(&flag);
    let mut studio = Studio::default();
    // Select a single view before applying any saved catalog appearance.
    if has("--moonrise") {
        studio.show_moonrise();
        load_profile(&mut studio);
    } else if has("--accent") {
        studio.show_accent();
    } else if has("--theme") {
        studio.show_designer();
    } else if has("--system") {
        studio.show_system();
    } else if has("--player") {
        studio.show_player();
    } else if has("--cutroom") {
        studio.show_cutroom();
    } else if has("--reel") {
        studio.show_reel();
    } else if has("--postcards") {
        studio.show_postcards();
    } else if has("--nightfall") {
        studio.show_nightfall();
    } else if has("--quiet-hours") {
        studio.show_quiet();
    } else if has("--focus") {
        studio.show_focus();
    } else if has("--volume") {
        studio.show_volume(255);
    } else if has("--controls") {
        studio.show_comparison(true);
    } else if has("--materials") {
        studio.show_materials();
    } else if has("--spring") {
        studio.show_keyboard(false);
    } else {
        let section = if has("--commands") { 12 } else { 0 };
        if has("--classic-library") {
            studio.show_library(section);
        } else {
            load_profile(&mut studio);
            studio.show_couture_library(section);
        }
        if has("--commands") {
            studio.toggle_commands();
        } else if !has("--library") && !has("--moonrise-library") {
            if has("--components") {
                studio.show_components();
            } else if has("--keyboard") {
                studio.show_keyboard(true);
            }
        }
    }
    if !has("--classic-workspace")
        && (studio.reel.visible
            || studio.nightfall.visible
            || studio.components.postcards.visible
            || studio.focus.visible
            || studio.quiet.visible
            || studio.volume.is_some())
    {
        studio.ui.set_couture(true);
        studio.set_glass(false);
    }
    if has("--solid") {
        studio.set_glass(false);
    } else if has("--liquid") || has("--glass") {
        studio.set_liquid(has("--liquid"));
    } else if !studio.ui.moonrise() {
        studio.set_liquid(true);
    }
    if has("--reduce-motion") {
        studio.set_os_reduce(true);
    }
    for arg in args {
        if let Some(ink) = arg
            .strip_prefix("--ink=")
            .and_then(forma_engine::ColorPicker::parse_hex)
        {
            studio.set_ink(ink);
        }
    }
    studio
}

// Combobox rows are virtual descendants of the query. Like the browser,
// keep them reachable by arrows and leave Tab for the surrounding actions.
fn tab_stop(ui: &mut forma_engine::Controls, reverse: bool) {
    for _ in 0..=ui.hits.len() {
        ui.tab(reverse);
        if ui.focus.and_then(|id| ui.command_option(id)).is_none() {
            return;
        }
    }
    ui.focus = None;
}

impl Desktop {
    fn new() -> Self {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let flags: Vec<_> = args.iter().map(String::as_str).collect();
        let mut studio = launch(&flags, moonrise_host::load);
        let profile = flags.contains(&"--profile");
        if profile {
            studio.show_library(0);
        }
        Self {
            prefs: preferences::Preferences::load(&mut studio.reel.room),
            timing: profile.then(timing::Timing::default),
            proxy: None,
            adapter: None,
            window: None,
            surface: None,
            studio,
            output: Default::default(),
            ime: None,
            clipboard: None,
            mouse: (-1., -1.),
            shift: false,
            command: false,
            offset: 0.,
            epoch: Instant::now(),
            last: Instant::now(),
            animating: false,
            wake: None,
            smoke: flags.contains(&"--smoke"),
        }
    }
    fn height(&self) -> f32 {
        let w = self.window.as_ref().unwrap();
        w.inner_size().height as f32 / w.scale_factor() as f32
    }
    fn scroll(&mut self, top: f32) {
        self.offset = top.clamp(0., (self.studio.layout.height - self.height()).max(0.));
    }
    fn ime_event(&mut self, event: winit::event::Ime) {
        use winit::event::Ime;
        if let Some(f) = self
            .ime
            .filter(|id| self.studio.ui.focus == Some(*id))
            .and_then(|id| self.studio.components.field(id))
        {
            match event {
                Ime::Preedit(text, caret) => f.preedit(&text, caret),
                Ime::Commit(text) => f.commit(&text),
                Ime::Disabled => f.cancel_preedit(),
                Ime::Enabled => {}
            }
        }
    }
    fn sync_ime(&mut self, w: &Window) {
        let s = &mut self.studio;
        let active =
            s.ui.focus
                .and_then(|id| s.ui.hit(id))
                .filter(|h| h.role == Role::Text)
                .map(|h| (h.id, h.rect));
        let next = active.map(|(id, _)| id);
        if self.ime != next {
            if let Some(f) = self.ime.and_then(|id| s.components.field(id)) {
                f.cancel_preedit();
            }
            self.ime = next;
            w.set_ime_allowed(next.is_some());
        }
        if let Some((id, r)) = active {
            if let Some(f) = s.components.field(id) {
                w.set_ime_cursor_area(
                    winit::dpi::LogicalPosition::new(r.x + f.caret_x(), r.y - self.offset),
                    LogicalSize::new(1., r.h),
                );
            }
        }
    }
    #[cfg(test)]
    fn handle_key(&mut self, key: &Key, down: bool, repeat: bool) {
        self.key_at(key, down, repeat, false)
    }
    fn key_at(&mut self, key: &Key, down: bool, repeat: bool, keypad: bool) {
        let s = &mut self.studio;
        if s.reel.room.overlay.top().is_some() {
            match key {
                Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown) if down => {
                    s.ui.tab(*key == Key::Named(NamedKey::ArrowUp));
                    return;
                }
                Key::Named(
                    NamedKey::Escape | NamedKey::Tab | NamedKey::Space | NamedKey::Enter,
                ) => (),
                _ => return,
            }
        }
        if down && s.reel.visible {
            let code = match key {
                Key::Named(NamedKey::ArrowUp) => Some('↑'),
                Key::Named(NamedKey::ArrowDown) => Some('↓'),
                Key::Named(NamedKey::PageUp) => Some('⇞'),
                Key::Named(NamedKey::PageDown) => Some('⇟'),
                Key::Named(NamedKey::Home) => Some('⇤'),
                Key::Named(NamedKey::End) => Some('⇥'),
                Key::Named(NamedKey::ArrowLeft) => Some('←'),
                Key::Named(NamedKey::ArrowRight) => Some('→'),
                Key::Named(NamedKey::Space) if !repeat => Some(' '),
                Key::Character(c) if !repeat => c.chars().next(),
                _ => None,
            };
            if code.is_some_and(|k| s.reel_key(k, self.command, self.shift)) {
                return;
            }
        }
        if down && s.components.postcards.visible {
            let code = match key {
                Key::Character(c) if !repeat => c.chars().next(),
                Key::Named(NamedKey::ArrowUp) => Some('↑'),
                Key::Named(NamedKey::ArrowDown) => Some('↓'),
                _ => None,
            };
            if code.is_some_and(|k| s.postcard_key(k, self.command, self.shift, keypad)) {
                return;
            }
        }
        if self.command
            && down
            && !repeat
            && matches!(key,Key::Character(c) if c.eq_ignore_ascii_case("s"))
            && s.scene_shortcut('s', self.shift)
        {
            return;
        }
        if down
            && !repeat
            && !self.command
            && !s.commands_open()
            && !s
                .ui
                .focus
                .is_some_and(|id| s.ui.hit(id).is_some_and(|h| h.role == Role::Text))
            && matches!(key,Key::Character(c) if c.as_str()=="/")
        {
            s.toggle_commands();
            return;
        }
        if self.command
            && !repeat
            && down
            && matches!(key,Key::Character(c) if c.eq_ignore_ascii_case("k"))
        {
            s.toggle_commands();
            return;
        }
        if s.commands_open()
            && down
            && !s
                .components
                .launcher
                .as_ref()
                .unwrap()
                .menu
                .query
                .is_composing()
        {
            match key {
                Key::Named(NamedKey::Escape) => {
                    s.dismiss_commands();
                    return;
                }
                Key::Named(NamedKey::Enter)
                    if s.ui.focus == Some(forma_studio::commands::QUERY) =>
                {
                    s.submit_field(forma_studio::commands::QUERY);
                    return;
                }
                Key::Named(k @ (NamedKey::PageUp | NamedKey::PageDown)) => {
                    s.ui.focus = Some(forma_studio::commands::QUERY);
                    s.command_wheel(if *k == NamedKey::PageUp { -5. } else { 5. });
                    return;
                }
                Key::Named(k @ (NamedKey::ArrowUp | NamedKey::ArrowDown)) => {
                    s.ui.focus = Some(forma_studio::commands::QUERY);
                    s.command_step(if *k == NamedKey::ArrowUp { -1 } else { 1 });
                    return;
                }
                _ => {}
            }
        }
        if s.reel.room.visible
            || s.components.postcards.visible
            || s.components.visible
            || s.components.accent.visible
            || s.components.moonrise.visible
            || s.commands_open()
        {
            if s.ui
                .focus
                .and_then(|id| s.components.field(id))
                .is_some_and(|f| f.is_composing())
            {
                return;
            }
            if (s.reel.room.visible
                || s.components.postcards.visible
                || s.components.library.visible
                || s.components.accent.visible
                || s.components.moonrise.visible)
                && down
                && *key == Key::Named(NamedKey::Enter)
            {
                if let Some(id) =
                    s.ui.focus
                        .filter(|&id| s.ui.hit(id).is_some_and(|h| h.role == Role::Text))
                {
                    s.submit_field(id);
                    if s.ui.focus == Some(id) && s.components.postcards.overlay.top().is_none() {
                        s.ui.focus = None;
                    }
                    return;
                }
            }
            if down
                && matches!(key, Key::Named(NamedKey::ArrowUp | NamedKey::ArrowDown))
                && s.ui.focus.is_some_and(|id| {
                    s.components.library.visible
                        && s.components
                            .library
                            .step_number(id, *key == Key::Named(NamedKey::ArrowUp))
                })
            {
                return;
            }
            if down
                && *key == Key::Named(NamedKey::Escape)
                && s.components.postcards.overlay.top().is_some()
            {
                s.cancel();
                return;
            }
            if let Some(field) = s.ui.focus.and_then(|id| s.components.field(id)) {
                if !down {
                    return;
                }
                match key {
                    Key::Character(c) if self.command => match c.to_ascii_lowercase().as_str() {
                        "a" => field.select(0, usize::MAX),
                        "v" => {
                            if self.clipboard.is_none() {
                                self.clipboard = arboard::Clipboard::new().ok()
                            }
                            if let Some(text) =
                                self.clipboard.as_mut().and_then(|c| c.get_text().ok())
                            {
                                field.replace(&text)
                            }
                        }
                        "x" | "c" if !field.selected().is_empty() => {
                            s.copy = Some(field.selected().to_owned());
                            if c.eq_ignore_ascii_case("x") {
                                field.replace("");
                            }
                        }
                        _ => {}
                    },
                    Key::Character(c) => field.replace(c),
                    Key::Named(NamedKey::Space) => field.replace(" "),
                    Key::Named(NamedKey::Backspace) => field.delete(true),
                    Key::Named(NamedKey::Delete) => field.delete(false),
                    Key::Named(NamedKey::Home) => field.jump(-1000, self.shift),
                    Key::Named(NamedKey::End) => field.jump(1000, self.shift),
                    Key::Named(NamedKey::ArrowLeft) => field.jump(-1, self.shift),
                    Key::Named(NamedKey::ArrowRight) => field.jump(1, self.shift),
                    Key::Named(NamedKey::Enter | NamedKey::Escape) => s.ui.focus = None,
                    _ => {}
                }
                if !matches!(key, Key::Named(NamedKey::Tab)) {
                    return;
                }
            }
            if down {
                match key {
                    Key::Named(NamedKey::Tab | NamedKey::Escape)
                        if s.components.moonrise.visible && s.components.moonrise.menu =>
                    {
                        s.cancel();
                        if *key == Key::Named(NamedKey::Escape) {
                            return;
                        }
                    }
                    Key::Named(NamedKey::Tab | NamedKey::Escape) if s.components.menu.is_some() => {
                        s.ui.focus = s.components.menu.take();
                        if *key == Key::Named(NamedKey::Escape) {
                            return;
                        }
                    }
                    Key::Named(k @ (NamedKey::ArrowDown | NamedKey::ArrowUp))
                        if s.menu_key(if *k == NamedKey::ArrowDown { 1 } else { -1 })
                            .is_some() =>
                    {
                        return
                    }
                    _ => {}
                }
            }
        }
        // Tabbed command buttons must not forward shortcuts to the obscured scene.
        if s.commands_open()
            && !matches!(
                key,
                Key::Named(NamedKey::Enter | NamedKey::Space | NamedKey::Tab)
            )
        {
            return;
        }
        if let Key::Character(c) = key {
            if down && !repeat && !self.command {
                if let Ok(digit) = c.parse::<u8>() {
                    if let Some(action) =
                        s.ui.wheel_digit(digit, self.epoch.elapsed().as_secs_f64())
                    {
                        s.apply(action);
                        return;
                    }
                }
            }
            if down && !repeat && !self.command && c.eq_ignore_ascii_case("g") {
                s.set_glass(!s.ui.theme.glass)
            } else if down && !repeat && !self.command && c.eq_ignore_ascii_case("l") {
                s.set_liquid(!(s.ui.theme.glass && s.ui.theme.liquid))
            }
            if let Some(i) = KEYS.iter().position(|k| k.eq_ignore_ascii_case(c)) {
                if !repeat {
                    s.key(id::KEY + i as u32, down)
                }
            }
            return;
        }
        let Key::Named(key) = key else { return };
        if matches!(key, NamedKey::Enter | NamedKey::Space) {
            if let Some(id) = s.ui.focus {
                if !repeat {
                    s.key(id, down)
                }
            }
            return;
        }
        if !down {
            return;
        }
        match key {
            NamedKey::Escape => {
                let modal = s.reel.room.overlay.top().is_some()
                    || s.nightfall.overlay.top().is_some()
                    || s.components.postcards.overlay.top().is_some();
                s.cancel();
                if !modal {
                    s.ui.focus = None;
                }
            }
            NamedKey::Tab => {
                tab_stop(&mut s.ui, self.shift);
                if let Some(r) = s.ui.focus.and_then(|id| s.ui.hit(id)).map(|h| h.rect) {
                    if r.y < self.offset || r.bottom() > self.offset + self.height() {
                        self.scroll(r.cy() - self.height() * 0.5);
                    }
                }
            }
            NamedKey::ArrowUp
            | NamedKey::ArrowRight
            | NamedKey::ArrowDown
            | NamedKey::ArrowLeft
            | NamedKey::Home
            | NamedKey::End => {
                let delta = match key {
                    NamedKey::ArrowUp | NamedKey::ArrowRight => 1,
                    NamedKey::Home => -100000,
                    NamedKey::End => 100000,
                    _ => -1,
                };
                if let Some(a) = s.ui.focus.and_then(|id| s.ui.step(id, delta)) {
                    s.apply(a)
                } else if *key == NamedKey::Home {
                    self.scroll(0.)
                } else if *key == NamedKey::End {
                    self.scroll(f32::MAX)
                } else {
                    self.scroll(self.offset - delta as f32 * 54.)
                }
            }
            NamedKey::PageUp | NamedKey::PageDown => {
                let direction = if *key == NamedKey::PageUp { 1 } else { -1 };
                if let Some(action) =
                    s.ui.focus
                        .and_then(|id| s.ui.step(id, direction * i32::from(s.ui.page_steps(id))))
                {
                    s.apply(action)
                } else {
                    self.scroll(self.offset - direction as f32 * self.height() * 0.8);
                }
            }
            _ => {}
        }
    }
    fn draw(&mut self, el: &ActiveEventLoop) {
        let w = self.window.as_ref().unwrap().clone();
        let size = w.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return;
        };
        let scale = w.scale_factor() as f32;
        self.studio
            .resize_viewport(size.width as f32 / scale, size.height as f32 / scale, scale);
        self.scroll(self.offset);
        self.studio.components.library.viewport = Some((self.offset, self.height()));
        let now = Instant::now();
        let dt = if self.animating || self.wake.is_some() {
            (now - self.last).as_secs_f32()
        } else {
            1. / 120.
        };
        self.last = now;
        self.animating = self.studio.render(dt);
        self.prefs.sync(&self.studio.reel.room);
        self.output.sync(&mut self.studio.reel);
        if let Some((name, data)) = self.studio.reel.output.take() {
            let dest = rfd::FileDialog::new()
                .set_file_name(name)
                .add_filter("Wave audio", &["wav"])
                .save_file();
            let reel = &mut self.studio.reel;
            match dest {
                None => reel.notify("Save cancelled"),
                Some(path) => match std::fs::write(path, data) {
                    Ok(()) => reel.export_result(true, "Audio mix saved"),
                    Err(_) => reel.export_result(false, "Could not save mix"),
                },
            }
            self.animating = true
        }
        if handle_files(&mut self.studio.components.postcards) {
            self.animating = true
        }
        self.sync_ime(&w);
        let surface = self.surface.as_mut().unwrap();
        surface.resize(width, height).expect("resize window");
        let mut buffer = surface.buffer_mut().expect("window buffer");
        let src = &self.studio.image;
        let (sw, sh) = (src.width() as usize, src.height() as usize);
        let frame = src.data();
        let ratio = self.studio.scale / scale;
        let bg = self.studio.ui.theme.paper;
        for (y, line) in buffer.chunks_exact_mut(size.width as usize).enumerate() {
            let row = (y as f32 * ratio + self.offset * self.studio.scale).round() as usize;
            if row >= sh {
                line.fill(bg);
                continue;
            }
            let pixels = &frame[row * sw * 4..(row + 1) * sw * 4];
            let convert = |p: &[u8]| u32::from_be_bytes([0, p[0], p[1], p[2]]);
            if line.len() == sw {
                for (out, p) in line.iter_mut().zip(pixels.chunks_exact(4)) {
                    *out = convert(p)
                }
            } else {
                for (x, out) in line.iter_mut().enumerate() {
                    *out = convert(&pixels[((x as f32 * ratio) as usize).min(sw - 1) * 4..])
                }
            }
        }
        buffer.present().expect("present Moonrise");
        if let Some(timing) = &mut self.timing {
            if timing.presented(&mut self.studio, &w, el, self.animating) {
                return;
            }
        }
        if let Some(adapter) = &mut self.adapter {
            adapter.update_if_active(|| accessibility::tree(&mut self.studio, scale, self.offset));
        }
        if self.smoke {
            println!(
                "Presented {} x {} using the native host",
                size.width, size.height
            );
            el.exit();
            return;
        }
        self.wake = None;
        if self.animating {
            w.request_redraw();
        } else if self.studio.timeout() > 0. {
            self.wake = Some(now + Duration::from_secs_f32(self.studio.timeout() + 0.01));
        }
        el.set_control_flow(self.wake.map_or(ControlFlow::Wait, ControlFlow::WaitUntil));
    }
}
impl ApplicationHandler<AccessEvent> for Desktop {
    fn user_event(&mut self, _: &ActiveEventLoop, event: AccessEvent) {
        self.studio.sync_clock(self.epoch.elapsed().as_secs_f64());
        if let AccessWindowEvent::ActionRequested(request) = event.window_event {
            accessibility::dispatch(&mut self.studio, request);
        }
        if let Some(w) = self.window.clone() {
            self.finish_event(&w)
        }
    }

    fn new_events(&mut self, _: &ActiveEventLoop, cause: StartCause) {
        if matches!(cause, StartCause::ResumeTimeReached { .. }) {
            if let Some(w) = &self.window {
                w.request_redraw()
            }
        }
    }
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attr = Window::default_attributes()
            .with_visible(false)
            .with_title(if self.studio.components.moonrise.visible {
                "Moonrise · Appearance"
            } else {
                "Moonrise · Interaction studio"
            })
            .with_inner_size(if self.studio.components.moonrise.visible {
                LogicalSize::new(600., 750.)
            } else if self.studio.ui.moonrise() && self.studio.components.library.visible {
                LogicalSize::new(1280., 800.)
            } else if self.studio.quiet.visible {
                LogicalSize::new(1080., 700.)
            } else if self.studio.focus.visible {
                LogicalSize::new(1160., 690.)
            } else if self.studio.volume.is_some() {
                LogicalSize::new(510., 524.)
            } else if self.studio.materials {
                LogicalSize::new(1360., 760.)
            } else if self.studio.keyboard {
                LogicalSize::new(560., 790.)
            } else {
                LogicalSize::new(1080., 840.)
            })
            .with_min_inner_size(LogicalSize::new(320., 360.));
        let w = Rc::new(el.create_window(attr).expect("open window"));
        self.studio
            .moonrise_system_light(w.theme() == Some(winit::window::Theme::Light));
        if let Some(proxy) = self.proxy.take() {
            self.adapter = Some(Adapter::with_event_loop_proxy(el, &w, proxy));
        }
        w.set_visible(true);
        let ctx = Context::new(w.clone()).expect("desktop context");
        self.surface = Some(Surface::new(&ctx, w.clone()).expect("window surface"));
        w.request_redraw();
        self.window = Some(w);
    }
    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        self.studio.sync_clock(self.epoch.elapsed().as_secs_f64());
        let Some(w) = self.window.clone() else { return };
        if let Some(adapter) = &mut self.adapter {
            adapter.process_event(&w, &event);
        }
        match event {
            WindowEvent::CloseRequested => {
                el.exit();
                return;
            }
            WindowEvent::RedrawRequested => {
                self.draw(el);
                return;
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {}
            WindowEvent::ThemeChanged(theme) => {
                self.studio
                    .moonrise_system_light(theme == winit::window::Theme::Light);
            }
            WindowEvent::Ime(event) => self.ime_event(event),
            WindowEvent::Focused(false) => {
                self.ime_event(winit::event::Ime::Disabled);
                self.studio.focus_lost();
                self.studio.playing = false
            }
            WindowEvent::ModifiersChanged(m) => {
                self.shift = m.state().shift_key();
                self.command = m.state().control_key() || m.state().super_key();
                self.studio.reel.modifiers(self.shift, self.command);
                return;
            }
            WindowEvent::KeyboardInput { event, .. } => self.key_at(
                &event.logical_key,
                event.state == ElementState::Pressed,
                event.repeat,
                event.location == winit::keyboard::KeyLocation::Numpad,
            ),
            WindowEvent::CursorLeft { .. } => self.studio.pointer(3, 0., 0.),
            // The benchmark supplies its own pointer trajectory. Ordinary
            // windows continue to react to all moves, including drags.
            WindowEvent::CursorMoved { .. } if self.timing.is_some() => return,
            WindowEvent::CursorMoved { position, .. } => {
                let pos = position.to_logical::<f32>(w.scale_factor());
                self.mouse = (pos.x, pos.y);
                let before = self.studio.ui.hover;
                self.studio.pointer(0, pos.x, pos.y + self.offset);
                let ui = &self.studio.ui;
                if !self.studio.reel.room.dragging()
                    && !self.studio.reel.timeline.dragging()
                    && !self.studio.components.postcards.resizing()
                    && before == ui.hover
                    && !(self.studio.reel.visible
                        && ui.hover.is_some_and(|id| self.studio.reel.tracks_hover(id)))
                    && !(ui.hover.is_some() && ui.theme.glass && ui.theme.liquid && !ui.reduced)
                    && !ui.hits.iter().any(|h| ui.dragging(h.id))
                {
                    return;
                }
                let role = ui.hover.and_then(|id| ui.hit(id)).map(|h| h.role);
                w.set_cursor(match role {
                    Some(Role::Text) => CursorIcon::Text,
                    Some(Role::Slider { .. }) => CursorIcon::EwResize,
                    Some(Role::Wheel { .. }) => CursorIcon::NsResize,
                    Some(_) => CursorIcon::Pointer,
                    None => CursorIcon::Default,
                });
            }
            WindowEvent::MouseInput {
                button: MouseButton::Right,
                state: ElementState::Pressed,
                ..
            } => {
                if !self.studio.commands_open() {
                    self.studio
                        .context(self.mouse.0, self.mouse.1 + self.offset);
                }
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                self.studio.pointer(
                    if state == ElementState::Pressed { 1 } else { 2 },
                    self.mouse.0,
                    self.mouse.1 + self.offset,
                );
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let dy = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y * 48.,
                    MouseScrollDelta::PixelDelta(pos) => pos.y as f32 / w.scale_factor() as f32,
                };
                if self.studio.commands_open() {
                    self.studio.command_wheel(-dy / 48.);
                } else if let Some(id) = self.studio.ui.hover.filter(|&id| {
                    self.studio
                        .ui
                        .hit(id)
                        .is_some_and(|h| matches!(h.role, Role::Wheel { .. }))
                }) {
                    if let Some(a) = self.studio.ui.scroll_wheel(id, -dy / 48.) {
                        self.studio.apply(a)
                    }
                } else {
                    let by =
                        self.studio
                            .scroll_layers(self.mouse.0, self.mouse.1 + self.offset, -dy);
                    self.scroll(self.offset + by);
                }
                if !self.studio.commands_open() {
                    self.studio
                        .pointer(0, self.mouse.0, self.mouse.1 + self.offset);
                }
            }
            _ => return,
        }
        self.finish_event(&w);
    }
}
impl Desktop {
    fn finish_event(&mut self, w: &Window) {
        if self.studio.components.moonrise.visible {
            moonrise_host::sync(&mut self.studio);
        }
        self.sync_ime(w);
        if let Some(top) = self.studio.scroll.take() {
            self.scroll(top)
        }
        if let Some(text) = self.studio.copy.take() {
            if self.clipboard.is_none() {
                self.clipboard = arboard::Clipboard::new().ok()
            }
            let success = self
                .clipboard
                .as_mut()
                .is_some_and(|c| c.set_text(text).is_ok());
            self.studio.copied(success);
        }
        w.request_redraw();
    }
}
fn handle_files(editor: &mut forma_studio::postcards::Postcards) -> bool {
    use std::io::Read;
    if std::mem::take(&mut editor.open) {
        let Some(path) = rfd::FileDialog::new()
            .add_filter("Moonrise preset", &["json"])
            .pick_file()
        else {
            editor.notify("Open cancelled");
            return true;
        };
        let mut bytes = Vec::new();
        if std::fs::File::open(path)
            .and_then(|f| f.take(8193).read_to_end(&mut bytes))
            .is_ok()
        {
            editor.import(&bytes);
        } else {
            editor.notify("Could not read preset")
        }
        return true;
    }
    if let Some((name, data)) = editor.output.take() {
        let png = name.ends_with(".png");
        let dialog = rfd::FileDialog::new().set_file_name(name).add_filter(
            if png { "PNG image" } else { "Moonrise preset" },
            &[if png { "png" } else { "json" }],
        );
        let Some(path) = dialog.save_file() else {
            editor.notify("Save cancelled");
            return true;
        };
        editor.notify(if std::fs::write(path, data).is_err() {
            "Could not save file"
        } else if png {
            "Image saved"
        } else {
            "Preset saved"
        });
        return true;
    }
    false
}
fn main() {
    let el = EventLoop::<AccessEvent>::with_user_event()
        .build()
        .expect("window event loop");
    let mut desktop = Desktop::new();
    desktop.proxy = Some(el.create_proxy());
    el.run_app(&mut desktop).expect("Moonrise");
}

#[cfg(test)]
mod tests {
    use super::*;
    use forma_studio::components::{NAME, TAG};

    #[test]
    fn native_catalog_routes_use_couture() {
        for args in [&[][..], &["--library"], &["--moonrise-library"]] {
            let s = launch(args, |_| {});
            assert!(s.ui.moonrise() && s.ui.couture());
            assert!(s.components.library.visible);
            assert_eq!(s.components.library.section, 0);
        }
        let s = launch(&["--commands"], |_| {});
        assert!(s.ui.couture() && s.commands_open());
        assert_eq!(s.components.library.section, 12);
        let s = launch(&["--keyboard"], |_| {});
        assert!(s.ui.couture() && s.keyboard && !s.components.library.visible);
        let s = launch(&["--components"], |_| {});
        assert!(s.ui.couture() && s.components.visible && !s.components.library.visible);
    }

    #[test]
    fn native_workspaces_default_to_solid_couture_and_retain_classic_launch() {
        for flag in [
            "--volume",
            "--quiet-hours",
            "--focus",
            "--nightfall",
            "--postcards",
            "--cutroom",
            "--player",
            "--reel",
        ] {
            let s = launch(&[flag], |_| {});
            assert!(s.ui.couture() && !s.ui.theme.glass);
            let classic = launch(&[flag, "--classic-workspace"], |_| {});
            assert!(!classic.ui.moonrise() && classic.ui.theme.glass);
        }
    }

    #[test]
    fn reduced_motion_survives_workspace_switches() {
        let mut s = launch(&["--quiet-hours", "--reduce-motion"], |_| {});
        assert!(s.ui.reduced);
        s.show_focus();
        s.resize_viewport(390., 844., 1.);
        s.render(0.);
        assert!(s.ui.reduced);
    }

    #[test]
    fn native_classic_and_demos_skip_catalog_profile() {
        fn unexpected(_: &mut Studio) {
            panic!("unexpected catalog profile load")
        }
        let s = launch(&["--classic-library"], unexpected);
        assert!(s.components.library.visible && !s.ui.moonrise() && !s.ui.couture());
        let s = launch(&["--spring"], unexpected);
        assert!(!s.components.visible && !s.keyboard && !s.ui.moonrise());
        let s = launch(&["--controls"], unexpected);
        assert!(s.materials && !s.ui.moonrise());
        let s = launch(&["--moonrise"], |_| {});
        assert!(s.components.moonrise.visible && !s.components.library.visible);
    }

    #[test]
    fn native_finish_overrides_saved_profile() {
        fn solid(s: &mut Studio) {
            assert!(s.components.moonrise.restore(
                r#"{"name":"Sample","accent":"Iris",
                "mode":"Dark","text_px":16,"translucency":false,"high_contrast":false}"#
            ));
        }
        assert!(!launch(&[], solid).ui.theme.glass);
        assert!(!launch(&["--solid"], |_| {}).ui.theme.glass);
        for (flag, liquid) in [("--glass", false), ("--liquid", true)] {
            let s = launch(&[flag], solid);
            assert!(s.ui.theme.glass);
            assert_eq!(s.ui.theme.liquid, liquid);
        }
    }

    #[test]
    fn moonrise_name_entry_and_menu_keys() {
        use forma_studio::moonrise;
        let mut d = Desktop::new();
        d.studio.show_moonrise();
        d.studio.resize_viewport(390., 740., 1.);
        d.studio.render(1.);
        let r = d.studio.ui.hit(moonrise::NAME).unwrap().rect;
        d.studio.pointer(1, r.cx(), r.cy());
        d.studio.pointer(2, r.cx(), r.cy());
        d.command = true;
        d.handle_key(&Key::Character("a".into()), true, false);
        d.command = false;
        d.handle_key(&Key::Character("L".into()), true, false);
        d.handle_key(&Key::Character("g".into()), true, false);
        d.handle_key(&Key::Named(NamedKey::Enter), true, false);
        assert_eq!(d.studio.components.moonrise.name.value(), "Lg");
        assert_eq!(d.studio.ui.focus, None);
        d.studio.ui.focus = Some(moonrise::ACCENT);
        d.handle_key(&Key::Named(NamedKey::ArrowDown), true, false);
        assert!(d.studio.components.moonrise.menu);
        d.handle_key(&Key::Named(NamedKey::Escape), true, false);
        assert!(!d.studio.components.moonrise.menu);
        assert_eq!(d.studio.ui.focus, Some(moonrise::ACCENT));
    }

    #[test]
    fn cutroom_quick_click_and_type_before_redraw() {
        use forma_studio::reel::{cutroom::FIND, PLAY};
        let mut d = Desktop::new();
        d.studio.show_cutroom();
        d.studio.resize_viewport(1280., 800., 1.);
        d.studio.render(1.);
        d.handle_key(&Key::Character("b".into()), true, false);
        d.studio.render(1.);
        let r = d.studio.ui.hit(FIND).unwrap().rect;
        d.studio.pointer(1, r.cx(), r.cy());
        d.studio.pointer(2, r.cx(), r.cy());
        for c in "Stillwater 512".chars() {
            let key = if c == ' ' {
                Key::Named(NamedKey::Space)
            } else {
                Key::Character(c.to_string().into())
            };
            d.handle_key(&key, true, false);
            d.handle_key(&key, false, false);
        }
        assert_eq!(d.studio.components.file_filter.value(), "Stillwater 512");
        d.handle_key(&Key::Named(NamedKey::Enter), true, false);
        d.handle_key(&Key::Named(NamedKey::Enter), false, false);
        assert_eq!(d.studio.ui.focus, Some(PLAY));
        assert_eq!(d.studio.reel.current, 4090);
        assert!(!d.studio.reel.transport.playing);
    }

    #[test]
    fn postcards_quick_typing_search_and_keypad() {
        use forma_studio::postcards as post;
        let mut d = Desktop::new();
        d.studio.show_postcards();
        d.studio.resize(900., 1.);
        d.studio.render(1.);
        d.studio
            .apply(forma_engine::Action::Activate(post::PAGE + 1));
        d.studio.render(1.);
        let r = d.studio.ui.hit(post::TAG).unwrap().rect;
        d.studio.pointer(1, r.cx(), r.cy());
        d.studio.pointer(2, r.cx(), r.cy());
        for c in "glow".chars() {
            d.handle_key(&Key::Character(c.to_string().into()), true, false);
        }
        d.handle_key(&Key::Named(NamedKey::Enter), true, false);
        d.studio.render(1.);
        assert_eq!(
            d.studio.ui.hit(post::TAGS + 2).unwrap().label,
            "Remove glow"
        );
        d.studio.apply(forma_engine::Action::Activate(post::PAGE));
        d.studio.render(1.);
        d.studio
            .apply(forma_engine::Action::Activate(post::PALETTE));
        d.studio.render(1.);
        d.handle_key(&Key::Named(NamedKey::ArrowDown), true, false);
        d.handle_key(&Key::Named(NamedKey::Enter), true, false);
        d.studio.render(1.);
        assert!(d
            .studio
            .ui
            .hit(post::PALETTE)
            .unwrap()
            .label
            .contains("Apricot"));
        assert_eq!(d.studio.ui.focus, Some(post::PALETTE));
        d.studio
            .apply(forma_engine::Action::Activate(post::PAGE + 2));
        d.studio.apply(forma_engine::Action::Activate(post::RECORD));
        d.key_at(&Key::Character("8".into()), true, false, true);
        d.studio.render(1.);
        assert_eq!(d.studio.ui.hit(post::RECORD).unwrap().label, "Num 8");
    }
    #[test]
    fn volume_keeps_page_and_end_keys_without_scrolling() {
        let mut d = Desktop::new();
        d.studio.show_volume(100);
        d.studio.resize_viewport(390., 300., 1.);
        d.studio.render(1.);
        d.studio.ui.focus = Some(60);
        let offset = d.offset;
        for (key, level) in [
            (NamedKey::PageUp, 78),
            (NamedKey::ArrowRight, 79),
            (NamedKey::PageDown, 69),
            (NamedKey::End, 100),
            (NamedKey::Home, 0),
        ] {
            d.handle_key(&Key::Named(key), true, false);
            d.studio.render(0.01);
            assert_eq!(d.studio.volume.unwrap().level(), level);
            assert_eq!(d.offset, offset);
        }
    }

    #[test]
    fn command_tab_skips_virtual_results_in_both_directions() {
        let mut s = launch(&["--commands"], |_| {});
        s.resize_viewport(800., 620., 1.);
        s.render(0.);
        let ids: Vec<_> =
            s.ui.hits
                .iter()
                .filter(|h| h.state.enabled() && s.ui.command_option(h.id).is_none())
                .map(|h| h.id)
                .collect();
        assert!(ids.len() > 1);
        assert!(s
            .ui
            .hits
            .iter()
            .any(|h| s.ui.command_option(h.id).is_some()));
        for reverse in [false, true] {
            s.ui.focus = None;
            for i in 0..=ids.len() {
                tab_stop(&mut s.ui, reverse);
                let idx = i % ids.len();
                assert_eq!(
                    s.ui.focus,
                    Some(ids[if reverse { ids.len() - 1 - idx } else { idx }])
                );
            }
        }
    }

    #[test]
    fn command_shortcut_accepts_text_and_return_before_render() {
        let mut d = Desktop::new();
        d.studio.resize(1120., 1.);
        d.studio.show_library(12);
        d.command = true;
        d.handle_key(&Key::Character("k".into()), true, false);
        d.command = false;
        for c in "quiet".chars() {
            d.handle_key(&Key::Character(c.to_string().into()), true, false);
        }
        d.handle_key(&Key::Named(NamedKey::Enter), true, false);
        assert!(d.studio.quiet.visible);
    }
    #[test]
    fn preedit_does_not_duplicate_committed_characters() {
        use winit::event::Ime;
        let mut d = Desktop::new();
        d.studio.show_components();
        d.studio.ui.focus = Some(TAG);
        d.ime = Some(TAG);
        d.ime_event(Ime::Preedit("e".into(), Some((1, 1))));
        d.handle_key(&Key::Character("e".into()), true, false);
        assert!(d.studio.components.tag.value().is_empty());
        d.ime_event(Ime::Commit("é".into()));
        assert_eq!(d.studio.components.tag.value(), "é");
    }
    #[test]
    fn typing_follows_quick_clicks_without_a_redraw() {
        let mut desktop = Desktop::new();
        desktop.studio.show_components();
        desktop.studio.resize(1120., 1.);
        desktop.studio.render(0.);
        for (id, letter) in [(NAME, "a"), (TAG, "s")] {
            let r = desktop.studio.ui.hit(id).unwrap().rect;
            for phase in [1, 2] {
                desktop.studio.pointer(phase, r.cx(), r.cy());
            }
            assert_eq!(desktop.studio.ui.focus, Some(id));
            let key = Key::Character(letter.into());
            desktop.handle_key(&key, true, false);
            desktop.handle_key(&key, false, false);
        }
        assert_eq!(desktop.studio.components.name.value(), "Moonrisea");
        assert_eq!(desktop.studio.components.tag.value(), "s");
    }

    #[test]
    fn native_time_input_updates_the_export_before_paint() {
        use forma_studio::quiet::{EXPORT, FROM};
        let mut d = Desktop::new();
        d.studio.show_quiet();
        d.studio.resize(390., 1.);
        d.studio.render(0.);
        d.studio.ui.focus = Some(FROM);
        for digit in ["1", "8"] {
            d.handle_key(&Key::Character(digit.into()), true, false);
        }
        d.handle_key(&Key::Named(NamedKey::ArrowUp), true, false);
        d.studio.apply(forma_engine::Action::Activate(EXPORT));
        let payload = d.studio.copy.unwrap();
        assert!(payload.contains("19:30") && payload.contains("690"));
    }
}
