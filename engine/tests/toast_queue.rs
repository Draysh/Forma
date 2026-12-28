use forma_engine::{rect, Canvas, Controls, Fonts, Surface, Toast};

const UNDO: u32 = 1;

fn paint(toast: &mut Toast, ui: &mut Controls, dt: f32) {
    let mut surface = Surface::new(204, 100).unwrap();
    let mut p = Canvas {
        pixels: &mut surface,
        fonts: &Fonts::default(),
        scale: 1.,
    };
    ui.begin(dt);
    toast.paint(ui, &mut p, rect(0., 0., 204., 100.), dt);
    ui.finish(&mut p);
}

#[test]
fn routine_notices_coalesce_behind_a_live_action_and_expire_in_order() {
    let mut toast = Toast::default();
    let mut ui = Controls::default();
    toast.show("Cut", Some((UNDO, "Undo")));
    paint(&mut toast, &mut ui, 6.9);
    for msg in ["A", "B", "C", "B", "D", "Cut"] {
        toast.enqueue(msg);
    }
    assert_eq!(toast.message(), Some("Cut"));
    assert_eq!(toast.action_id(), Some(UNDO));
    paint(&mut toast, &mut ui, 0.2);
    assert_eq!(toast.action_id(), None);
    assert!(ui.hit(UNDO).is_none());
    for name in ["B", "C", "D"] {
        assert_eq!(toast.message(), Some(name));
        paint(&mut toast, &mut ui, 3.6);
    }
    assert!(!ui.moving);
    assert_eq!(toast.message(), None);
    toast.enqueue("E");
    toast.enqueue("F");
    paint(&mut toast, &mut ui, 30.);
    assert!(!ui.moving);
    assert_eq!(toast.message(), None);
}

#[test]
fn focused_or_hovered_undo_can_rest_and_resume_without_replaying() {
    for keyboard in [true, false] {
        let mut ui = Controls::default();
        let mut toast = Toast::default();
        let long = "Restore all previous selections";
        toast.show("Moved to archive", Some((UNDO, long)));
        paint(&mut toast, &mut ui, 6.);
        let hit = ui.hit(UNDO).unwrap();
        assert_eq!(hit.label, long);
        let b = hit.rect;
        assert!(b.x >= 0. && b.right() <= 204.);
        if keyboard {
            ui.focus = Some(UNDO);
        } else {
            ui.pointer(0, b.cx(), b.cy());
        }
        paint(&mut toast, &mut ui, 12.);
        assert!(!ui.moving);
        assert_eq!(toast.action_id(), Some(UNDO));
        ui.focus = None;
        ui.pointer(0, 0., 0.);
        paint(&mut toast, &mut ui, 0.2);
        assert!(ui.moving);
        assert_eq!(toast.action_id(), Some(UNDO));
        paint(&mut toast, &mut ui, 0.9);
        assert!(!ui.moving);
        assert_eq!(toast.action_id(), None);
    }
}

#[test]
fn retiring_an_action_cancels_pending_releases_even_if_the_id_is_reused() {
    let mut toast = Toast::default();
    let mut ui = Controls::default();
    toast.show("Cut", Some((UNDO, "Undo")));
    paint(&mut toast, &mut ui, 0.3);
    let r = ui.hit(UNDO).unwrap().rect;
    ui.pointer(1, r.cx(), r.cy());
    ui.key(UNDO, true);
    toast.enqueue("Stale");
    toast.show("New edit", Some((UNDO, "Undo")));
    assert_eq!(toast.action_id(), None);
    paint(&mut toast, &mut ui, 0.3);
    assert_eq!(ui.description(UNDO), Some("New edit"));
    assert_eq!(ui.pointer(2, r.cx(), r.cy()), None);
    assert_eq!(ui.key(UNDO, false), None);
    toast.dismiss();
    assert_eq!(toast.message(), None);
    toast.enqueue("Export in progress");
    toast.enqueue("Export complete");
    toast.clear();
    paint(&mut toast, &mut ui, 0.01);
    assert!(ui.hit(UNDO).is_none());
    assert!(!ui.moving);
}
