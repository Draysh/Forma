use forma_engine::{Dock, TreeIndex};

#[test]
fn nested_filter_keeps_ancestors_once_and_restores_expansion() {
    let mut index = TreeIndex::new(
        [
            (1, 0, "Films"),
            (2, 1, "2026"),
            (3, 2, "Blue water"),
            (4, 2, "Blue waves"),
            (5, 1, "Dunes"),
            (6, 0, "News"),
        ]
        .map(|(i, d, s)| (i, d, s.into())),
    );
    assert_eq!(index.rows(""), [(1, 0), (6, 0)]);
    index.toggle(1);
    assert_eq!(index.rows(""), [(1, 0), (2, 1), (5, 1), (6, 0)]);
    assert_eq!(index.rows("BLUE wa"), [(1, 0), (2, 1), (3, 2), (4, 2)]);
    assert_eq!(index.rows("blue water"), [(1, 0), (2, 1), (3, 2)]);
    assert!(!index.expanded(2));
    assert_eq!(index.rows(" "), [(1, 0), (2, 1), (5, 1), (6, 0)]);
}

#[test]
fn tab_order_and_layout_restore_are_atomic() {
    let mut dock = Dock::new([vec![1, 2], vec![3]], [4, 5], 250., (220., 400.));
    let before = dock.state();
    dock.place(1, 0, 1);
    assert_eq!(dock.state().tabs[0], [2, 1]);
    dock.place(3, 0, 1);
    assert!(!dock.open(1));
    assert_eq!(dock.state().tabs[0], [2, 3, 1]);
    dock.toggle(0);
    let saved = dock.state();
    assert!(dock.restore(before.clone()));
    for i in 0..4 {
        let mut broken = saved.clone();
        match i {
            0 => broken.widths[1] = f32::NAN,
            1 => broken.selected[1] = Some(3),
            2 => broken.tabs[0][0] = 3,
            _ => broken.widths[0] = 401.,
        }
        assert!(!dock.restore(broken));
        assert_eq!(dock.state(), before)
    }
    assert!(dock.restore(saved.clone()));
    assert_eq!(dock.state(), saved);
    dock.place(3, 1, 0);
    assert!(dock.open(1));
    assert!(!dock.open(0));
}
