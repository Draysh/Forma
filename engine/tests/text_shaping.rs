use forma_engine::{
    rect, rgb, Canvas, Controls, FontStyle, Fonts, Glyph, Item, Surface, TextField,
};

fn frame(field: &mut TextField, scale: f32, focused: bool, width: f32) -> Surface {
    let mut ui = Controls::default();
    let mut surface = Surface::new((320. * scale) as u32, (70. * scale) as u32).unwrap();
    surface.fill(rgb(ui.theme.paper));
    ui.focus = focused.then_some(1);
    ui.begin(1.);
    let mut canvas = Canvas {
        pixels: &mut surface,
        scale,
        fonts: &Fonts::default(),
    };
    ui.text_input(
        &mut canvas,
        1,
        rect(5., 5., width, 54.),
        Item::new("Name", Glyph::Pencil),
        field,
        false,
    );
    ui.finish(&mut canvas);
    surface
}

#[test]
fn edit_clusters_without_splitting_accents_flags_or_zwj() {
    let mut field = TextField::new("ae\u{301}👩‍💻🇩🇰", 24);
    field.delete(true);
    assert_eq!(field.value(), "ae\u{301}👩‍💻");
    field.jump(-1, true);
    assert_eq!(field.selected(), "👩‍💻");
    field.delete(false);
    assert_eq!(field.value(), "ae\u{301}");
    field.jump(-1, false);
    assert_eq!(field.selection(), (1, 1));
    field.delete(false);
    assert_eq!(field.value(), "a");
    let field = TextField::new("x👩‍💻", 3);
    assert_eq!(field.value(), "x");
}

#[test]
fn composition_does_not_mutate_selection_or_commit_early() {
    let mut field = TextField::new("abcd", 8);
    field.select(3, 1);
    let initial = frame(&mut field, 1., true, 280.);
    field.preedit("été", Some((2, 2)));
    let preedit = frame(&mut field, 1., true, 280.);
    assert!(preedit.data() != initial.data());
    let pos = field.caret_x();
    assert_eq!(field.selected(), "bc");
    assert_eq!(field.anchor_and_caret(), (3, 1));
    field.preedit("été", Some((3, 3)));
    frame(&mut field, 1., true, 280.);
    assert!(field.caret_x() > pos);
    field.preedit("", None);
    assert!(!field.is_composing());
    assert!(frame(&mut field, 1., true, 280.).data() == initial.data());
    field.preedit("é", None);
    field.commit("ê");
    assert_eq!(field.value(), "aêd");
    assert_eq!(field.selection(), (2, 2));
    field.preedit("ø", Some((1, 1)));
    frame(&mut field, 1., true, 280.);
    frame(&mut field, 1., false, 280.);
    assert!(!field.is_composing());
    assert_eq!(field.value(), "aêd");
}

#[test]
fn shaped_glyph_and_hit_positions_match_across_scales() {
    let mut composed = TextField::new("Café", 32);
    let mut decomposed = TextField::new("Cafe\u{301}", 32);
    let mut first = 0.;
    for scale in [1., 1.25, 2.] {
        let a = frame(&mut composed, scale, true, 280.);
        let b = frame(&mut decomposed, scale, true, 280.);
        assert!(a.data() == b.data());
        if first == 0. {
            first = composed.caret_x();
        }
        assert!((first - decomposed.caret_x()).abs() < 0.01);
        decomposed.select_at(first - 1., false);
        assert_eq!(decomposed.selection(), (5, 5));
    }
}

#[test]
fn bidi_runs_long_lines_and_registered_fallback_are_bounded() {
    let mut fonts = Fonts::default();
    assert!(!fonts.add_fallback(b"invalid"));
    assert!(fonts.add_fallback(include_bytes!("../assets/Outfit-Regular.ttf")));
    let mut pixels = Surface::new(390, 85).unwrap();
    let mut canvas = Canvas {
        pixels: &mut pixels,
        scale: 1.5,
        fonts: &fonts,
    };
    for s in [
        "ab مرحبا 12 ✨",
        "אבג",
        "قلم",
        "🌳🚴🏼",
        "देवनागरी",
        "text \u{200d}\u{200c}\u{202e}!",
        "hello Cafe\u{301}",
        "Проверка",
    ] {
        let width = canvas.width(s, 17., FontStyle::Body);
        let pen = canvas.text(s, 12., 24., 17., FontStyle::Body, 0xffffff);
        assert!((width + 12. - pen).abs() < 0.01);
        let mut field = TextField::new(s, 48);
        frame(&mut field, 1.5, true, 100.);
        assert!((48. - 0.01..=84.01).contains(&field.caret_x()));
        field.select(0, usize::MAX);
        frame(&mut field, 1.5, true, 100.);
    }
    let mut field = TextField::new("אבג", 24);
    frame(&mut field, 1., true, 280.);
    let end = field.caret_x();
    field.select(0, 0);
    assert!(field.caret_x() > end);
}
