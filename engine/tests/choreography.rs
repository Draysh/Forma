use forma_engine::{rect, rgb, Canvas, ChoiceStyle, Controls, Fonts, Kitten, Role, Surface};

fn frame(ui: &mut Controls, dt: f32, draw: impl FnOnce(&mut Controls, &mut Canvas)) -> Surface {
    let mut image = Surface::new(360, 208).unwrap();
    image.fill(rgb(ui.theme.paper));
    let fonts = Fonts::default();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &fonts,
        scale: 1.,
    };
    ui.begin(dt);
    draw(ui, &mut p);
    ui.finish(&mut p);
    image
}

#[test]
fn commit_after_preview_sends_a_wave_back_through_the_stars() {
    let mut ui = Controls::default();
    let rating = |n| {
        move |ui: &mut Controls, p: &mut Canvas| {
            ui.rating(p, 1, rect(0., 18., 250., 50.), n);
        }
    };
    frame(&mut ui, 0., rating(2));
    ui.pointer(0, 225., 43.);
    let preview = frame(&mut ui, 1., rating(2));
    assert_eq!(ui.hit(5).unwrap().role, Role::Choice(false));
    let lead = frame(&mut ui, 0.09, rating(5));
    assert_eq!(ui.hit(5).unwrap().role, Role::Choice(true));
    let tail = frame(&mut ui, 0.18, rating(5));
    let changed = |image: &Surface, x: usize| {
        (0..100).any(|y| {
            let index = y * 360 + x;
            image.pixels()[index..index + 50] != preview.pixels()[index..index + 50]
        })
    };
    assert!(changed(&lead, 200) && !changed(&lead, 0));
    assert!(changed(&tail, 0));
    let final_image = frame(&mut ui, 1., rating(5));
    assert!(!ui.moving && final_image.data() == preview.data());
}

#[test]
fn reversals_settle_and_reduced_motion_removes_all_transient_marks() {
    let mut ui = Controls::default();
    ui.theme.glass = true;
    ui.theme.liquid = true;
    let group = |on: bool| {
        move |ui: &mut Controls, p: &mut Canvas| {
            ui.choice(
                p,
                1,
                rect(10., 10., 140., 44.),
                "Filter",
                on,
                ChoiceStyle::Chip,
            );
            ui.choice(
                p,
                2,
                rect(160., 10., 180., 44.),
                "Group",
                on,
                ChoiceStyle::Card,
            );
            ui.aspect_ratios(
                p,
                3,
                rect(10., 60., 180., 90.),
                &[(16, 9), (3, 4)],
                usize::from(on),
            );
            ui.toggle(p, 5, rect(10., 150., 160., 42.), "On", on);
        }
    };
    let original = frame(&mut ui, 0., group(false));
    assert!(!ui.moving);
    frame(&mut ui, 0.08, group(true));
    assert!(ui.moving);
    frame(&mut ui, 0.06, group(false));
    let still = frame(&mut ui, 1., group(false));
    assert!(!ui.moving && still.data() == original.data());
    frame(&mut ui, 0.10, group(true));
    ui.reduced = true;
    let quiet = frame(&mut ui, 0.001, group(false));
    assert!(!ui.moving && quiet.data() == original.data());
}

#[test]
fn kitten_greets_once_and_rests_while_pointer_stays() {
    let mut ui = Controls::default();
    let mut kitten = Kitten::default();
    let mut pet = |ui: &mut Controls, p: &mut Canvas| {
        kitten.draw(ui, p, 1, rect(10., 10., 124., 136.), "Pet")
    };
    let plain = frame(&mut ui, 0., &mut pet);
    ui.pointer(0, 75., 63.);
    let wave = frame(&mut ui, 0.15, &mut pet);
    let resting = frame(&mut ui, 1., &mut pet);
    assert!(!ui.moving && wave.data() != resting.data());
    ui.pointer(0, 80., 66.);
    assert!(frame(&mut ui, 0.15, &mut pet).data() == resting.data() && !ui.moving);
    ui.reduced = true;
    assert!(frame(&mut ui, 0.01, &mut pet).data() == plain.data() && !ui.moving);
}
