# Modal

A layer over the page that keeps the keyboard and pointer to itself: what dialogs, sheets and drawers share.

```sh
cargo incular add modal
```

- Works with incular 0.1.6
- Also adds: focus_panel, theme

## ui/modal.rs

```rust
//! A layer over the page that keeps the keyboard and pointer to itself: what
//! dialogs, sheets and drawers share.
//!
//! It dims the page, moves focus in, keeps it there and gives it back when
//! it closes. Escape and a click on the dimmed page close it.

use super::{focus_panel::focus_panel, theme::Theme};
use incular::{
    gestures::TraversalEdgeBehavior,
    prelude::*,
    widgets::{BuildContext, ModalBarrier},
};
use std::rc::Rc;

type Content = Rc<dyn Fn(&BuildContext<'_>, Size) -> Widget>;

/// Content over the page while a signal you own is true.
#[derive(Clone)]
pub struct Modal {
    label: String,
    open: Signal<bool>,
    content: Content,
    role: SemanticRole,
    alignment: Alignment,
    dismissible: bool,
    dim: u8,
    on_escape: Option<Rc<dyn Fn()>>,
}

impl Modal {
    /// `label` is the accessible name; `content` is given the size of the
    /// window, which it must fit in.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        open: Signal<bool>,
        content: impl Fn(&BuildContext<'_>, Size) -> Widget + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            open,
            content: Rc::new(content),
            role: SemanticRole::Dialog,
            alignment: Alignment::CENTER,
            dismissible: true,
            dim: 128,
            on_escape: None,
        }
    }

    /// Defaults to a dialog.
    #[must_use]
    pub fn role(mut self, role: SemanticRole) -> Self {
        self.role = role;
        self
    }

    /// Where in the window the content goes. Defaults to the center.
    #[must_use]
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = alignment;
        self
    }

    /// Whether Escape and a click outside close it. Defaults to true.
    #[must_use]
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    /// How dark the window behind it gets, up to 255. Defaults to 128.
    #[must_use]
    pub fn dim(mut self, dim: u8) -> Self {
        self.dim = dim;
        self
    }

    /// What Escape does instead of closing a dismissible modal.
    #[must_use]
    pub fn on_escape(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_escape = Some(Rc::new(callback));
        self
    }

    fn build(&self, scope: &FocusScopeNode, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let (modal, scope) = (self.clone(), scope.clone());
        OverlayPortal::new(SizedBox::shrink())
            .show(self.open.get())
            .root_overlay(true)
            .overlay_child_layout_builder(move |context, layout| {
                theme.provide(modal.overlay(&scope, context, layout.overlay_size))
            })
            .into()
    }

    /// Returns whether Escape did something.
    fn escape(&self) -> bool {
        if let Some(on_escape) = &self.on_escape {
            on_escape();
        } else if self.dismissible {
            self.open.set(false);
        } else {
            return false;
        }
        true
    }

    fn overlay(&self, scope: &FocusScopeNode, context: &BuildContext<'_>, window: Size) -> Widget {
        let close = self.open.clone();
        let barrier = ModalBarrier::new()
            .color(Color::rgba(0, 0, 0, self.dim))
            .dismissible(self.dismissible)
            .semantics_label("Close dialog")
            .on_dismiss(move || {
                close.set(false);
            });
        let modal = self.clone();
        let content = (self.content)(context, window);
        let trapped = focus_panel(scope.clone(), content, move || modal.escape());
        Positioned::new(
            Stack::new([
                Widget::from(
                    Positioned::new(barrier)
                        .left(0.0)
                        .top(0.0)
                        .right(0.0)
                        .bottom(0.0),
                ),
                Semantics::new(trapped)
                    .role(self.role)
                    .label(self.label.clone())
                    .scopes_route(true)
                    .container(true)
                    .explicit_child_nodes(true)
                    .into(),
            ])
            .alignment(self.alignment),
        )
        .left(0.0)
        .top(0.0)
        .width(window.width)
        .height(window.height)
        .into()
    }
}

/// The title of a dialog or sheet, with a line of explanation under it.
#[must_use]
pub fn heading(theme: &Theme, title: &str, description: Option<&str>) -> Widget {
    let title = Text::new(title).style(Theme::title(theme.popover_foreground));
    let mut lines: Vec<Widget> = vec![Semantics::new(title).header(true).into()];
    lines.extend(description.map(|description| {
        Text::new(description)
            .style(Theme::text(theme.muted_foreground))
            .into()
    }));
    stacked(lines, 6.0)
}

/// Sections under each other, as wide as the panel they are in.
#[must_use]
pub fn stacked(children: Vec<Widget>, spacing: f32) -> Widget {
    Column::new(children)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(spacing)
        .into()
}

/// Buttons at the end of the bottom row.
#[must_use]
pub fn footer(actions: Vec<Widget>) -> Widget {
    Row::new(actions)
        .main_axis_alignment(MainAxisAlignment::End)
        .spacing(8.0)
        .into()
}

impl From<Modal> for Widget {
    fn from(value: Modal) -> Self {
        Self::with_mounted_value_and_deactivate(
            || {
                let scope = FocusScopeNode::new();
                scope.set_traversal_edge_behavior(TraversalEdgeBehavior::ClosedLoop);
                scope
            },
            move |scope, context| value.build(scope, context),
            |_| {},
        )
    }
}
```
