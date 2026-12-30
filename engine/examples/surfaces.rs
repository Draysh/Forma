//! An isolated overlay. Run with cargo run --release --example surfaces.
//! The caller owns the background, the scale and the snapshot revision.
use forma_engine::{
    rect, rgb, tokens::Palette, Backdrop, Canvas, FontStyle, Fonts, Glyph, HostMaterial, Layer,
    Surface, SurfaceMode, Theme,
};
use tiny_skia::{IntRect, PixmapPaint, Transform};

fn main() {
    // One static crop provides the same art behind all three faces. This could
    // be a window wallpaper. Never pass a media surface or screen capture here.
    let art = Surface::decode_png(include_bytes!("../web/homecoming.png"))
        .unwrap()
        .clone_rect(IntRect::from_xywh(1390, 120, 744, 600).unwrap())
        .unwrap();
    let mut image = Surface::new(2328, 756).unwrap();
    let theme = Theme::default();
    let palette = Palette::from(theme);
    image.fill(rgb(theme.paper));
    let fonts = Fonts::default();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &fonts,
        scale: 2.,
    };
    for (i, (name, mode)) in [
        ("Solid", SurfaceMode::Solid),
        ("Translucent", SurfaceMode::Translucent),
        ("Refractive", SurfaceMode::Refractive),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 12. + i as f32 * 384.;
        let bounds = rect(x, 12., 372., 300.);
        p.pixels.draw_pixmap(
            (x * 2.) as i32,
            24,
            art.as_ref(),
            &PixmapPaint::default(),
            Transform::identity(),
            None,
        );
        let backdrop = (mode == SurfaceMode::Refractive).then_some(Backdrop {
            pixels: &art,
            bounds,
            scale: 2.,
            revision: 1,
        });
        let panel = rect(x + 43., 226., 286., 68.);
        let material = HostMaterial {
            mode,
            backdrop,
            reduced_transparency: false,
        };
        let actual = p.host_surface(panel, 25., theme.well, theme, Layer::Button, material);
        assert_eq!(actual, mode);
        for (offset, action) in [
            (-104., "restart"),
            (-56., "previous-frame"),
            (56., "next-frame"),
            (104., "repeat"),
        ] {
            let glyph = Glyph::for_action(action, false).unwrap_or(Glyph::MISSING);
            p.glyph(
                glyph,
                panel.cx() + offset,
                panel.cy(),
                20.,
                palette.well_ink,
            );
        }
        p.dot(panel.cx(), panel.cy(), 21., theme.ink);
        p.glyph(
            Glyph::Play,
            panel.cx(),
            panel.cy(),
            Glyph::playback_size(42.),
            theme.paper,
        );
        p.center(
            name,
            rect(x, 315., 372., 54.),
            18.,
            FontStyle::Label,
            palette.background_ink,
        );
    }
    std::fs::create_dir_all("proof").unwrap();
    image.save_png("proof/surfaces.png").unwrap();
}
