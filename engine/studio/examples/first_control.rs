//! Run with cargo run --locked --release -p forma-studio --example first_control
//! This example only needs forma-engine, softbuffer 0.4 and winit 0.30.
use forma_engine::{rect, rgb, Action, Canvas, Controls, Fonts, Surface};
use softbuffer::Context;
use std::{rc::Rc, time::Instant};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::{ElementState, MouseButton, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

const VOLUME: u32 = 1;

#[derive(Default)]
struct App {
    window: Option<Rc<Window>>,
    presenter: Option<softbuffer::Surface<Rc<Window>, Rc<Window>>>,
    pixels: Option<Surface>,
    fonts: Fonts,
    ui: Controls,
    volume: f32,
    cursor: (f32, f32),
    previous: Option<Instant>,
}

impl App {
    fn apply(&mut self, action: Option<Action>) {
        if let Some(Action::Set(VOLUME, value)) = action {
            self.volume = value;
        }
    }

    fn draw(&mut self, scale: f32, width: u32, height: u32) {
        let now = Instant::now();
        let dt = self
            .previous
            .replace(now)
            .map_or(0., |t| (now - t).as_secs_f32());
        let image = self
            .pixels
            .get_or_insert_with(|| Surface::new(width, height).unwrap());
        if (image.width(), image.height()) != (width, height) {
            *image = Surface::new(width, height).unwrap();
        }
        image.fill(rgb(self.ui.theme.paper));
        let mut canvas = Canvas {
            pixels: image,
            scale,
            fonts: &self.fonts,
        };
        self.ui.begin(dt);
        let bounds = rect(
            28.,
            height as f32 / scale * 0.5 - 40.,
            (width as f32 / scale - 56.).max(60.),
            80.,
        );
        self.ui.precise_slider(
            &mut canvas,
            VOLUME,
            bounds,
            "Volume",
            (0., 100.),
            self.volume,
        );
        self.ui.finish(&mut canvas);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attrs = Window::default_attributes()
            .with_title("Forma · Volume")
            .with_inner_size(LogicalSize::new(420., 160.))
            .with_min_inner_size(LogicalSize::new(260., 120.));
        let window = Rc::new(events.create_window(attrs).unwrap());
        let context = Context::new(window.clone()).unwrap();
        self.presenter = Some(softbuffer::Surface::new(&context, window.clone()).unwrap());
        window.request_redraw();
        self.window = Some(window);
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(window) = self.window.clone() else {
            return;
        };
        let scale = window.scale_factor() as f32;
        match event {
            WindowEvent::CloseRequested => return events.exit(),
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = (position.x as f32 / scale, position.y as f32 / scale);
                let action = self.ui.pointer(0, self.cursor.0, self.cursor.1);
                self.apply(action);
            }
            WindowEvent::MouseInput {
                state,
                button: MouseButton::Left,
                ..
            } => {
                let phase = if state == ElementState::Pressed { 1 } else { 2 };
                let action = self.ui.pointer(phase, self.cursor.0, self.cursor.1);
                self.apply(action);
                self.ui.focus = Some(VOLUME);
            }
            WindowEvent::Focused(false) => {
                self.ui.pointer(3, -1., -1.);
                self.ui.focus = None;
            }
            WindowEvent::KeyboardInput { event, .. } if event.state == ElementState::Pressed => {
                self.ui.focus = Some(VOLUME);
                let step = match event.logical_key {
                    Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => 1,
                    Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => -1,
                    _ => 0,
                };
                if step != 0 {
                    self.apply(self.ui.step(VOLUME, step));
                }
            }
            WindowEvent::RedrawRequested => {
                let size = window.inner_size();
                let (Some(w), Some(h)) = (size.width.try_into().ok(), size.height.try_into().ok())
                else {
                    return;
                };
                self.draw(scale, size.width, size.height);
                let surface = self.presenter.as_mut().unwrap();
                surface.resize(w, h).unwrap();
                let mut pixels = surface.buffer_mut().unwrap();
                for (out, rgba) in pixels
                    .iter_mut()
                    .zip(self.pixels.as_ref().unwrap().data().chunks_exact(4))
                {
                    *out = u32::from_be_bytes([0, rgba[0], rgba[1], rgba[2]]);
                }
                pixels.present().unwrap();
                if !self.ui.moving {
                    return;
                }
            }
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {}
            _ => return,
        }
        window.request_redraw();
    }
}

fn main() {
    EventLoop::new()
        .unwrap()
        .run_app(&mut App {
            volume: 64.,
            ..App::default()
        })
        .unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn volume_responds_to_drag_and_step() {
        let mut app = App {
            volume: 64.,
            ..App::default()
        };
        app.draw(1., 420, 160);
        for (phase, x) in [(1, 125.), (0, 320.), (2, 320.)] {
            let action = app.ui.pointer(phase, x, 80.);
            app.apply(action);
            app.draw(1., 420, 160);
        }
        assert!(app.volume > 64. && app.volume < 100.);
        let before = app.volume;
        app.apply(app.ui.step(VOLUME, -1));
        assert_eq!(app.volume, before - 1.);
        app.draw(1.5, 630, 240);
        assert!(app.ui.hit(VOLUME).is_some());
    }
}
