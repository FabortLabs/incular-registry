# Focus panel

Floating content that takes the keyboard while it is open: what popovers and dialogs share.

```sh
cargo incular add focus_panel
```

- Works with incular 0.1.6
- Also adds: pressable

## ui/focus_panel.rs

```rust
//! Floating content that takes the keyboard while it is open: what popovers
//! and dialogs share.

use super::pressable::Pressable;
use incular::{
    gestures::{KeyEventResult, reading_order_by},
    prelude::*,
};
use std::rc::Rc;

/// Focuses the first control in `child`, in reading order, when it opens, or the panel itself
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

/// Lets [`focus_panel`] focus `button` only when there is nothing else, for
/// close buttons that come before the content.
#[must_use]
pub fn focused_last(button: Pressable) -> Widget {
    Widget::with_mounted_value(
        || {
            let node = FocusNode::new();
            node.set_debug_label(Some(LAST.into()));
            node
        },
        move |node, _| button.clone().focus_node(node.clone()).into(),
    )
}

const LAST: &str = "focused last";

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
    let controls = scope
        .scope_focus_node()
        .descendants()
        .into_iter()
        .filter(|node| {
            node.can_request_focus() && !node.skip_traversal() && node.scope_owner().is_none()
        })
        .collect();
    let mut controls = reading_order_by(controls, FocusNode::bounds);
    controls.sort_by_key(|node| node.debug_label().as_deref() == Some(LAST));
    if let Some(first) = controls.first() {
        first.request_focus();
    }
}
```
