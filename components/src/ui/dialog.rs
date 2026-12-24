//! A window over the page that must be answered or closed first.

use super::{
    button::{Button, ButtonVariant},
    focus_panel::focus_panel,
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::{
    gestures::TraversalEdgeBehavior,
    prelude::*,
    widgets::{BuildContext, IntrinsicHeight, ModalBarrier},
};
use std::rc::Rc;

type Content = Rc<dyn Fn(&BuildContext<'_>) -> Widget>;

/// A modal dialog bound to a signal you own.
///
/// Put it anywhere in the tree: it takes no space, and covers the window
/// while the signal is true. Focus moves into the dialog, stays there and
/// goes back when it closes.
#[derive(Clone)]
pub struct Dialog {
    title: String,
    open: Signal<bool>,
    description: Option<String>,
    content: Option<Content>,
    actions: Option<Rc<dyn Fn() -> Vec<Widget>>>,
    width: f32,
    dismissible: bool,
}

impl Dialog {
    #[must_use]
    pub fn new(title: impl Into<String>, open: Signal<bool>) -> Self {
        Self {
            title: title.into(),
            open,
            description: None,
            content: None,
            actions: None,
            width: 440.0,
            dismissible: true,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Content under the description, built when the dialog opens.
    #[must_use]
    pub fn content(mut self, content: impl Fn(&BuildContext<'_>) -> Widget + 'static) -> Self {
        self.content = Some(Rc::new(content));
        self
    }

    /// Buttons at the bottom right. They close the dialog by setting its
    /// signal to false.
    #[must_use]
    pub fn actions(mut self, actions: impl Fn() -> Vec<Widget> + 'static) -> Self {
        self.actions = Some(Rc::new(actions));
        self
    }

    /// The widest the dialog gets.
    #[must_use]
    pub fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    /// Whether Escape, a click outside and a close button close the dialog.
    /// Turn it off when the user has to pick an action.
    #[must_use]
    pub fn dismissible(mut self, dismissible: bool) -> Self {
        self.dismissible = dismissible;
        self
    }

    fn build(&self, scope: &FocusScopeNode, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let (dialog, scope) = (self.clone(), scope.clone());
        OverlayPortal::new(SizedBox::shrink())
            .show(self.open.get())
            .root_overlay(true)
            .overlay_child_layout_builder(move |context, layout| {
                theme.provide(dialog.overlay(&theme, &scope, context, layout.overlay_size))
            })
            .into()
    }

    fn overlay(
        &self,
        theme: &Theme,
        scope: &FocusScopeNode,
        context: &BuildContext<'_>,
        window: Size,
    ) -> Widget {
        const MARGIN: f32 = 16.0;
        let close = self.open.clone();
        let barrier = ModalBarrier::new()
            .color(Color::rgba(0, 0, 0, 128))
            .dismissible(self.dismissible)
            .semantics_label("Close dialog")
            .on_dismiss(move || {
                close.set(false);
            });
        let panel = Container::new()
            .constraints(Constraints::new(
                0.0,
                self.width
                    .min(2.0f32.mul_add(-MARGIN, window.width).max(0.0)),
                0.0,
                2.0f32.mul_add(-MARGIN, window.height).max(0.0),
            ))
            .child(self.panel(theme, context));

        let (escape, dismissible) = (self.open.clone(), self.dismissible);
        let trapped = focus_panel(scope.clone(), panel, move || {
            if dismissible {
                escape.set(false);
            }
            dismissible
        });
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
                    .role(SemanticRole::Dialog)
                    .label(self.title.clone())
                    .scopes_route(true)
                    .container(true)
                    .explicit_child_nodes(true)
                    .into(),
            ])
            .alignment(Alignment::CENTER),
        )
        .left(0.0)
        .top(0.0)
        .width(window.width)
        .height(window.height)
        .into()
    }

    fn panel(&self, theme: &Theme, context: &BuildContext<'_>) -> Widget {
        let mut heading: Vec<Widget> = vec![
            Semantics::new(
                Text::new(self.title.clone()).style(Theme::title(theme.popover_foreground)),
            )
            .header(true)
            .into(),
        ];
        heading.extend(self.description.clone().map(|description| {
            Text::new(description)
                .style(Theme::text(theme.muted_foreground))
                .into()
        }));
        let mut sections: Vec<Widget> = vec![column(heading, 6.0)];
        sections.extend(self.content.as_ref().map(|content| {
            Flexible::new(IntrinsicHeight::new(SingleChildScrollView::new(content(
                context,
            ))))
            .into()
        }));
        sections.extend(self.actions.as_ref().map(|actions| {
            Row::new(actions())
                .main_axis_alignment(MainAxisAlignment::End)
                .spacing(8.0)
                .into()
        }));
        let mut layers: Vec<Widget> = vec![
            Container::new()
                .padding(EdgeInsets::all(24.0))
                .decoration(theme.popover_decoration())
                .child(column(sections, 20.0))
                .into(),
        ];
        if self.dismissible {
            let open = self.open.clone();
            let close = Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    open.set(false);
                });
            layers.push(Positioned::new(close).top(12.0).right(12.0).into());
        }
        Stack::new(layers).into()
    }
}

fn column(children: Vec<Widget>, spacing: f32) -> Widget {
    Column::new(children)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(spacing)
        .into()
}

impl From<Dialog> for Widget {
    fn from(value: Dialog) -> Self {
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
