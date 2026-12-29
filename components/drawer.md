# Drawer

A panel that rises from the bottom of the window and can be dragged down to close.

```sh
cargo incular add drawer
```

- Works with incular 0.1.6
- Also adds: modal, pressable, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    drawer::Drawer, switch::Switch, theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};

fn choice(label: &'static str, on: Signal<bool>) -> Widget {
    let text = Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        ExcludeSemantics::new(Text::new(label).style(Theme::text(color))).into()
    });
    Row::new([
        Widget::from(Expanded::new(text)),
        Switch::new(label, on).into(),
    ])
    .into()
}

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let (show, done) = (open.clone(), open.clone());
    let (mail, push) = (Signal::new(true), Signal::new(false));
    let drawer = Drawer::new("Notifications", open, move |_| {
        Column::new([
            choice("Email", mail.clone()),
            choice("On this device", push.clone()),
        ])
        .spacing(12.0)
        .into()
    })
    .description("Choose how we reach you.")
    .actions(move || {
        let done = done.clone();
        vec![
            Button::new("Done")
                .on_press(move || {
                    done.set(false);
                })
                .into(),
        ]
    });
    Row::new([
        Widget::from(
            Button::new("Notifications")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        drawer.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
```

## ui/drawer.rs

```rust
//! A panel that rises from the bottom of the window and can be dragged down
//! to close.

use super::{
    modal::{Modal, footer, heading, stacked},
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, IntrinsicHeight},
};
use std::rc::Rc;

/// How far down a drag must end for the drawer to close.
const CLOSE_DISTANCE: f32 = 80.0;

type Content = Rc<dyn Fn(&BuildContext<'_>) -> Widget>;

/// A modal panel at the bottom of the window, bound to a signal you own.
///
/// Put it anywhere in the tree: it takes no space, and covers the window
/// while the signal is true. Escape, a click outside, and pressing its handle
/// or dragging it down close it.
#[derive(Clone)]
pub struct Drawer {
    title: String,
    open: Signal<bool>,
    description: Option<String>,
    content: Content,
    actions: Option<Rc<dyn Fn() -> Vec<Widget>>>,
}

impl Drawer {
    /// `content` is built when the drawer opens. The drawer is as tall as it
    /// needs; content that does not fit scrolls.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        open: Signal<bool>,
        content: impl Fn(&BuildContext<'_>) -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            open,
            description: None,
            content: Rc::new(content),
            actions: None,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Buttons at the bottom.
    #[must_use]
    pub fn actions(mut self, actions: impl Fn() -> Vec<Widget> + 'static) -> Self {
        self.actions = Some(Rc::new(actions));
        self
    }

    fn panel(&self, dragged: &Signal<f32>, context: &BuildContext<'_>, window: Size) -> Widget {
        let theme = Theme::of(context);
        let mut sections = vec![
            heading(&theme, &self.title, self.description.as_deref()),
            Flexible::new(IntrinsicHeight::new(SingleChildScrollView::new((self
                .content)(
                context
            ))))
            .into(),
        ];
        sections.extend(self.actions.as_ref().map(|actions| footer(actions())));
        let body = Padding::new(
            EdgeInsets::only(24.0, 0.0, 24.0, 24.0),
            stacked(sections, 20.0),
        );
        let panel = Container::new()
            .constraints(Constraints::new(
                window.width,
                window.width,
                0.0,
                window.height * 0.85,
            ))
            .decoration(theme.popover_decoration())
            .child(stacked(
                vec![self.handle(dragged), Flexible::new(body).into()],
                0.0,
            ));
        Transform::new(
            AffineTransform::translation(Offset::new(0.0, dragged.get())),
            panel,
        )
        .into()
    }

    fn handle(&self, dragged: &Signal<f32>) -> Widget {
        let open = self.open.clone();
        let bar = Pressable::new("Close", |theme, state| {
            let color = if state.hovered || state.pressed {
                theme.muted_foreground
            } else {
                theme.input
            };
            Container::new()
                .height(32.0)
                .alignment(Alignment::CENTER)
                .child(
                    Container::new().width(48.0).height(5.0).decoration(
                        BoxDecoration::new()
                            .color(color)
                            .border_radius(BorderRadius::circular(2.5)),
                    ),
                )
                .into()
        })
        // Focus starts in the content; Escape closes by keyboard.
        .skip_traversal(true)
        .on_press(move || {
            open.set(false);
        });
        let (update, end, cancel) = (dragged.clone(), dragged.clone(), dragged.clone());
        let open = self.open.clone();
        GestureDetector::new(bar)
            .exclude_from_semantics(true)
            .on_vertical_drag_update(move |details| {
                update.update(|dragged| *dragged = (*dragged + details.delta.y).max(0.0));
            })
            .on_vertical_drag_end(move |_| {
                if end.get_untracked() >= CLOSE_DISTANCE {
                    open.set(false);
                }
                end.set(0.0);
            })
            .on_vertical_drag_cancel(move || {
                cancel.set(0.0);
            })
            .into()
    }
}

impl From<Drawer> for Widget {
    fn from(value: Drawer) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Signal::new(0.0),
            move |dragged, _| {
                let (drawer, dragged) = (value.clone(), dragged.clone());
                Modal::new(
                    value.title.clone(),
                    value.open.clone(),
                    move |context, window| drawer.panel(&dragged, context, window),
                )
                .alignment(Alignment::BOTTOM_CENTER)
                .into()
            },
            |_| {},
        )
    }
}
```
