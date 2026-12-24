//! Floating content that takes the keyboard while it is open: what popovers
//! and dialogs share.

use incular::{gestures::KeyEventResult, prelude::*};
use std::rc::Rc;

/// Focuses the first control in `child` when it opens, or the panel itself
/// when there is none, and calls `on_escape` for Escape.
///
/// A text field counts only when it has a focus node of its own, as `Input` does.
///
/// `on_escape` returns whether it used the key.
pub fn focus_panel(
    scope: FocusScopeNode,
    child: impl Into<Widget>,
    on_escape: impl Fn() -> bool + 'static,
) -> Widget {
    let child = child.into();
    let on_escape: Rc<dyn Fn() -> bool> = Rc::new(on_escape);
    Widget::with_mounted_value_and_deactivate(
        {
            let scope = scope.clone();
            move || scope.request_scope_focus()
        },
        move |(), _| panel(&scope, child.clone(), on_escape.clone()),
        |()| {},
    )
}

fn panel(scope: &FocusScopeNode, child: Widget, on_escape: Rc<dyn Fn() -> bool>) -> Widget {
    let entered = scope.clone();
    let scoped = FocusScope::new(child)
        .node(scope.clone())
        .on_focus_change(move |focused| {
            if focused && entered.has_primary_focus() {
                focus_first(&entered);
            }
        });
    Focus::new(scoped)
        .can_request_focus(false)
        .skip_traversal(true)
        .include_semantics(false)
        .on_key_event(move |_, event| {
            let escape = event.state.is_down() && event.code == Code::Escape && !event.is_composing;
            if escape && on_escape() {
                KeyEventResult::Handled
            } else {
                KeyEventResult::Ignored
            }
        })
        .into()
}

fn focus_first(scope: &FocusScopeNode) {
    let first = scope
        .scope_focus_node()
        .descendants()
        .into_iter()
        .find(|node| {
            node.can_request_focus() && !node.skip_traversal() && node.scope_owner().is_none()
        });
    if let Some(first) = first {
        first.request_focus();
    }
}
