//! Project the shared controls into a native accessibility tree on request.
use accesskit::{
    Action, ActionData, ActionRequest, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate,
};
use forma_engine::{Action as Change, Id, Role as Kind};
use forma_studio::Studio;
const ROOT: NodeId = NodeId(0);
fn node_id(id: Id) -> NodeId {
    NodeId(u64::from(id) + 1)
}

pub fn tree(s: &mut Studio, scale: f32, scroll: f32) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_label("Forma");
    let mut nodes = Vec::with_capacity(s.ui.hits.len() + 1);
    let mut focus = ROOT;
    for h in &s.ui.hits {
        let id = node_id(h.id);
        root.push_child(id);
        if s.ui.focus == Some(h.id) {
            focus = id
        }
        let mut n = Node::new(match h.role {
            Kind::Button | Kind::Choice(_) => Role::Button,
            Kind::Checkbox(_) => Role::CheckBox,
            Kind::Dropdown(_) => Role::ComboBox,
            Kind::Toggle(_) => Role::Switch,
            Kind::Text => Role::TextInput,
            Kind::Slider { .. } => Role::Slider,
            Kind::Wheel { .. } => Role::SpinButton,
        });
        let r = h.rect;
        n.set_bounds(Rect {
            x0: (r.x * scale) as f64,
            y0: ((r.y - scroll) * scale) as f64,
            x1: (r.right() * scale) as f64,
            y1: ((r.bottom() - scroll) * scale) as f64,
        });
        n.set_label(h.label.clone());
        if let Some(description) = s.ui.description(h.id) {
            n.set_description(description.to_owned());
        }
        match h.state {
            forma_engine::ControlState::ReadOnly => n.set_read_only(),
            forma_engine::ControlState::Loading => {
                n.set_busy();
                n.set_disabled();
            }
            forma_engine::ControlState::Disabled => n.set_disabled(),
            forma_engine::ControlState::Invalid => n.set_invalid(accesskit::Invalid::True),
            _ => {}
        }
        n.add_action(Action::Focus);
        n.add_action(Action::ScrollIntoView);
        if !matches!(
            h.role,
            Kind::Wheel { .. } | Kind::Slider { .. } | Kind::Text
        ) {
            n.add_action(Action::Click)
        }
        match h.role {
            Kind::Button => {}
            Kind::Checkbox(b) | Kind::Toggle(b) | Kind::Choice(b) => n.set_toggled(b.into()),
            Kind::Dropdown(b) => n.set_expanded(b),
            Kind::Wheel { count, value } => {
                n.set_min_numeric_value(0.);
                n.set_max_numeric_value((count - 1).into());
                n.set_numeric_value(value.into());
                n.set_numeric_value_step(1.);
                n.add_action(Action::Increment);
                n.add_action(Action::Decrement);
                n.add_action(Action::SetValue);
            }
            Kind::Slider { min, max, value } => {
                n.set_min_numeric_value(min.into());
                n.set_max_numeric_value(max.into());
                n.set_numeric_value(value.into());
                n.set_numeric_value_step(s.ui.slider_step(h.id).unwrap_or(1.).into());
                n.add_action(Action::Increment);
                n.add_action(Action::Decrement);
                n.add_action(Action::SetValue);
            }
            Kind::Text => {
                if let Some(field) = s.components.field(h.id) {
                    n.set_value(field.value().to_owned());
                    n.add_action(Action::SetValue);
                    n.add_action(Action::ReplaceSelectedText);
                }
            }
        }
        nodes.push((id, n));
    }
    nodes.push((ROOT, root));
    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(ROOT)),
        tree_id: TreeId::ROOT,
        focus,
    }
}

pub fn dispatch(s: &mut Studio, request: ActionRequest) {
    if request.target_tree != TreeId::ROOT {
        return;
    }
    let Ok(id) = Id::try_from(request.target_node.0.wrapping_sub(1)) else {
        return;
    };
    let Some(h) = s.ui.hit(id) else { return };
    if !h.state.enabled() {
        return;
    }
    let role = h.role;
    match request.action {
        Action::Focus | Action::ScrollIntoView => {
            s.scroll = Some((h.rect.y - 32.).max(0.));
            if request.action == Action::Focus {
                s.ui.focus = Some(id);
            }
        }
        Action::Click if !matches!(role, Kind::Wheel { .. } | Kind::Text | Kind::Slider { .. }) => {
            s.apply(Change::Activate(id))
        }
        Action::Increment | Action::Decrement => {
            if let Some(a) = s.ui.step(
                id,
                if request.action == Action::Increment {
                    1
                } else {
                    -1
                },
            ) {
                s.apply(a)
            }
        }
        Action::SetValue | Action::ReplaceSelectedText => match (role, request.data) {
            (Kind::Text, Some(ActionData::Value(v))) => {
                if let Some(f) = s.components.field(id) {
                    if request.action == Action::SetValue {
                        f.select(0, usize::MAX)
                    }
                    f.replace(&v);
                }
            }
            (Kind::Wheel { count, .. }, Some(ActionData::NumericValue(v))) if v.is_finite() => s
                .apply(Change::Set(
                    id,
                    (v as f32).round().clamp(0., (count - 1) as f32),
                )),
            (Kind::Slider { min, max, .. }, Some(ActionData::NumericValue(v))) if v.is_finite() => {
                s.apply(Change::Set(id, (v as f32).clamp(min, max)))
            }
            _ => {}
        },
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_tree_tracks_focus_values_and_scrolled_bounds() {
        let mut s = Studio::default();
        s.show_keyboard(true);
        s.resize(390., 2.);
        s.render(2.);
        let id = forma_studio::id::TRAVEL;
        let request = |action| ActionRequest {
            action,
            target_tree: TreeId::ROOT,
            target_node: node_id(id),
            data: None,
        };
        dispatch(&mut s, request(Action::Focus));
        dispatch(&mut s, request(Action::Increment));
        s.render(1.);
        let update = tree(&mut s, 2., 42.);
        assert_eq!(update.focus, node_id(id));
        let n = &update
            .nodes
            .iter()
            .find(|(k, _)| *k == update.focus)
            .unwrap()
            .1;
        assert_eq!(n.role(), Role::Slider);
        assert_eq!(n.numeric_value(), Some(3.));
        assert_eq!(
            n.bounds().unwrap().y0,
            ((s.ui.hit(id).unwrap().rect.y - 42.) * 2.) as f64
        );
    }

    #[test]
    fn native_time_columns_report_cyclic_values() {
        let mut s = Studio::default();
        s.show_quiet();
        s.resize(770., 1.25);
        s.render(0.);
        let target_node = node_id(forma_studio::quiet::UNTIL + 1);
        for action in [Action::Focus, Action::Decrement] {
            dispatch(
                &mut s,
                ActionRequest {
                    action,
                    target_node,
                    target_tree: TreeId::ROOT,
                    data: None,
                },
            );
        }
        s.render(0.016);
        let update = tree(&mut s, 1.25, 0.);
        let n = &update
            .nodes
            .iter()
            .find(|(k, _)| *k == target_node)
            .unwrap()
            .1;
        assert_eq!(update.focus, target_node);
        assert_eq!(n.role(), Role::SpinButton);
        assert_eq!(n.numeric_value(), Some(59.));
    }
}

#[cfg(test)]
mod catalog_accessibility {
    use super::*;
    #[test]
    fn chart_summaries_reach_the_native_tree() {
        let mut s = Studio::default();
        s.show_library(9);
        s.resize(390., 1.);
        for i in 0..6 {
            for view in 0..2 {
                let id = 6400 + i * 100 + view;
                s.apply(Change::Activate(id));
                s.render(0.1);
                let update = tree(&mut s, 1., 0.);
                let (_, node) = update
                    .nodes
                    .iter()
                    .find(|(k, _)| *k == node_id(id))
                    .unwrap();
                assert!(node
                    .description()
                    .is_some_and(|s| s.chars().any(|c| c.is_ascii_digit())));
            }
        }
    }
}
