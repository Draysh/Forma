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

// Studio command keys are stable across filtering and paging. The high bit
// keeps them separate from ordinary control IDs and the results container.
fn accessible_id(s: &Studio, id: Id) -> NodeId {
    s.ui.command_option(id).map_or_else(
        || node_id(id),
        |option| NodeId((1 << 63) | (u64::from(option.query) << 32) | u64::from(option.key)),
    )
}

pub fn tree(s: &mut Studio, scale: f32, scroll: f32) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_label("Moonrise");
    let mut nodes = Vec::with_capacity(s.ui.hits.len() + 1);
    let mut focus = ROOT;
    for h in &s.ui.hits {
        let option = s.ui.command_option(h.id);
        let id = accessible_id(s, h.id);
        if option.is_none() {
            root.push_child(id);
        }
        if s.ui.focus == Some(h.id) {
            focus = id
        }
        let mut n = Node::new(match h.role {
            Kind::Choice(_) if option.is_some() => Role::ListBoxOption,
            Kind::Button | Kind::Choice(_) => Role::Button,
            Kind::Text if h.id == forma_studio::commands::QUERY && s.commands_open() => {
                Role::EditableComboBox
            }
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
            if matches!(h.role, Kind::Slider { .. }) {
                n.set_value(description.to_owned());
            } else {
                n.set_description(description.to_owned());
            }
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
            Kind::Choice(selected) if option.is_some() => {
                n.set_selected(selected);
                n.set_position_in_set(option.unwrap().position - 1);
            }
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
                let step = f64::from(s.ui.slider_step(h.id).unwrap_or(1.));
                n.set_numeric_value_step(step);
                n.set_numeric_value_jump(step * f64::from(s.ui.page_steps(h.id)));
                n.add_action(Action::Increment);
                n.add_action(Action::Decrement);
                n.add_action(Action::SetValue);
            }
            Kind::Text => {
                let results = s.ui.hits.iter().filter_map(|row| {
                    let info = s.ui.command_option(row.id)?;
                    (info.query == h.id).then_some((row, info))
                });
                if n.role() == Role::EditableComboBox || results.clone().next().is_some() {
                    let list_id = NodeId((1 << 62) | u64::from(h.id));
                    let mut list = Node::new(Role::ListBox);
                    list.set_label("Results");
                    list.set_size_of_set(0);
                    for (row, info) in results {
                        let child = accessible_id(s, row.id);
                        list.push_child(child);
                        list.set_size_of_set(info.total);
                        if row.role == Kind::Choice(true) {
                            n.set_active_descendant(child);
                        }
                    }
                    n.set_expanded(true);
                    n.push_controlled(list_id);
                    root.push_child(list_id);
                    nodes.push((list_id, list));
                }
                if let Some(field) = s.components.field(h.id) {
                    n.set_value(field.value().to_owned());
                    n.add_action(Action::SetValue);
                    n.add_action(Action::ReplaceSelectedText);
                }
            }
        }
        // Keep values and descriptions available while matching dispatch's
        // state guard. Inactive controls cannot take focus or change value.
        if !h.state.enabled() {
            n.clear_actions();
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
    let Some(h) =
        s.ui.hits
            .iter()
            .find(|h| accessible_id(s, h.id) == request.target_node)
    else {
        return;
    };
    let id = h.id;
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
            (_, Some(ActionData::NumericValue(v))) if request.action == Action::SetValue => {
                if let Some(edit) = s.ui.range_value(id, v) {
                    s.apply(edit);
                }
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
    fn inactive_controls_expose_values_without_unavailable_actions() {
        use forma_engine::ControlState::{Disabled, Loading, ReadOnly};
        let mut s = Studio::default();
        for (i, state) in [Disabled, Loading, ReadOnly].into_iter().enumerate() {
            let id = 100 + i as Id;
            s.ui.with_state(state, |ui| {
                ui.register(
                    id,
                    forma_engine::rect(0., 0., 80., 32.),
                    "Muted",
                    Kind::Toggle(true),
                );
            });
            let update = tree(&mut s, 1., 0.);
            let (_, node) = update
                .nodes
                .iter()
                .find(|(k, _)| *k == node_id(id))
                .unwrap();
            assert_eq!(node.toggled(), Some(true.into()));
            assert!(!node.supports_action(Action::Focus));
            assert!(!node.supports_action(Action::Click));
        }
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

#[cfg(test)]
mod palette_tests {
    use super::*;
    use forma_studio::commands::QUERY;
    #[test]
    fn search_owns_focus_while_virtual_results_keep_their_keys() {
        let mut s = Studio::default();
        s.resize_viewport(800., 620., 1.);
        s.render(1.);
        s.toggle_commands();
        s.render(1.);
        let first = accessible_id(&s, QUERY + 4);
        s.command_step(49);
        s.render(1.);
        let update = tree(&mut s, 1., 0.);
        let node = |id| &update.nodes.iter().find(|(k, _)| *k == id).unwrap().1;
        assert_eq!(update.focus, node_id(QUERY));
        let query = node(update.focus);
        assert_eq!(query.role(), Role::EditableComboBox);
        let list = node(query.controls()[0]);
        assert_eq!(list.role(), Role::ListBox);
        assert!(list.size_of_set().unwrap() >= 50);
        let active = node(query.active_descendant().unwrap());
        assert_eq!(active.position_in_set(), Some(49));
        assert_eq!(active.is_selected(), Some(true));
        assert!(!list.children().contains(&first));
        dispatch(
            &mut s,
            ActionRequest {
                action: Action::Click,
                target_node: first,
                target_tree: TreeId::ROOT,
                data: None,
            },
        );
        assert!(s.commands_open());
        s.components
            .field(QUERY)
            .unwrap()
            .replace("no-such-command");
        s.render(1.);
        let empty = tree(&mut s, 1., 0.);
        let query = &empty
            .nodes
            .iter()
            .find(|(k, _)| *k == node_id(QUERY))
            .unwrap()
            .1;
        assert_eq!(query.active_descendant(), None);
        assert_eq!(empty.focus, node_id(QUERY));
    }
}
