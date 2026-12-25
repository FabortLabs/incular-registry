# Sonner

Short messages that stack in a corner and go away by themselves.

```sh
cargo incular add sonner
```

- Works with incular 0.1.6
- Also adds: button, countdown, icon, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    sonner::{Toast, ToastHandle, ToastVariant, Toaster},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let toasts = ToastHandle::new();
    let show = toasts.clone();
    let button = Button::new("Send invitation")
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.show(
                Toast::new("Invitation sent")
                    .description("Grace gets it in a minute.")
                    .variant(ToastVariant::Success)
                    .action("Undo", || {}),
            );
        });
    let page = SizedBox::expand().child(Center::new(button));
    Toaster::new(toasts, page).into()
}

/// A button that shows `toast`, in a page with room for it.
fn page(label: &str, toast: impl Fn() -> Toast + 'static) -> Widget {
    let toasts = ToastHandle::new();
    let show = toasts.clone();
    let button = Button::new(label)
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.show(toast());
        });
    Toaster::new(toasts, SizedBox::expand().child(Center::new(button))).into()
}
```

## Examples

### Plain

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    sonner::{Toast, ToastHandle, Toaster},
};
use incular::prelude::*;

/// A button that shows `toast`, in a page with room for it.
fn page(label: &str, toast: impl Fn() -> Toast + 'static) -> Widget {
    let toasts = ToastHandle::new();
    let show = toasts.clone();
    let button = Button::new(label)
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.show(toast());
        });
    Toaster::new(toasts, SizedBox::expand().child(Center::new(button))).into()
}

pub fn plain() -> Widget {
    page("Save", || Toast::new("Saved"))
}
```

### Error

Screen readers announce it at once.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    sonner::{Toast, ToastHandle, ToastVariant, Toaster},
};
use incular::prelude::*;

/// A button that shows `toast`, in a page with room for it.
fn page(label: &str, toast: impl Fn() -> Toast + 'static) -> Widget {
    let toasts = ToastHandle::new();
    let show = toasts.clone();
    let button = Button::new(label)
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.show(toast());
        });
    Toaster::new(toasts, SizedBox::expand().child(Center::new(button))).into()
}

pub fn error() -> Widget {
    page("Send", || {
        Toast::new("Not sent")
            .description("You are offline.")
            .variant(ToastVariant::Error)
    })
}
```

### Until it is closed

Without a `duration` it does not go away on its own.

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    sonner::{Toast, ToastHandle, Toaster},
};
use incular::prelude::*;

/// A button that shows `toast`, in a page with room for it.
fn page(label: &str, toast: impl Fn() -> Toast + 'static) -> Widget {
    let toasts = ToastHandle::new();
    let show = toasts.clone();
    let button = Button::new(label)
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            show.show(toast());
        });
    Toaster::new(toasts, SizedBox::expand().child(Center::new(button))).into()
}

pub fn lasting() -> Widget {
    page("Update", || {
        Toast::new("A new version is ready")
            .duration(None)
            .action("Restart", || {})
    })
}
```

## ui/sonner.rs

```rust
//! Short messages that stack in a corner and go away by themselves.

use super::{
    button::{Button, ButtonSize, ButtonVariant},
    countdown::pause,
    icon::{Glyph, icon},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, KeyedSubtree, MouseRegion},
};
use std::{rc::Rc, time::Duration};

const WIDTH: f32 = 340.0;
const MARGIN: f32 = 16.0;

/// What a [`Toast`] is about.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum ToastVariant {
    #[default]
    Neutral,
    Success,
    Error,
}

type Action = (String, Rc<dyn Fn()>);

/// A message for a [`Toaster`].
#[derive(Clone)]
pub struct Toast {
    title: String,
    description: Option<String>,
    variant: ToastVariant,
    action: Option<Action>,
    duration: Option<Duration>,
}

impl Toast {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            description: None,
            variant: ToastVariant::default(),
            action: None,
            duration: Some(Duration::from_secs(5)),
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    #[must_use]
    pub fn variant(mut self, variant: ToastVariant) -> Self {
        self.variant = variant;
        self
    }

    /// A button in the toast, which closes it. Offer the action elsewhere
    /// too, since the toast goes away.
    #[must_use]
    pub fn action(mut self, label: impl Into<String>, on_press: impl Fn() + 'static) -> Self {
        self.action = Some((label.into(), Rc::new(on_press)));
        self
    }

    /// How long it stays. `None` keeps it until it is closed. Defaults to
    /// five seconds.
    #[must_use]
    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = duration;
        self
    }
}

#[derive(Clone)]
struct Shown {
    id: u64,
    toast: Toast,
}

/// Adds and removes toasts. Create it once, keep it with the app's state and
/// clone it to wherever toasts come from.
#[derive(Clone)]
pub struct ToastHandle {
    shown: Signal<Vec<Shown>>,
    next: Signal<u64>,
}

impl Default for ToastHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl ToastHandle {
    #[must_use]
    pub fn new() -> Self {
        Self {
            shown: Signal::new(Vec::new()),
            next: Signal::new(0),
        }
    }

    pub fn show(&self, toast: Toast) {
        let _ = self.open(toast);
    }

    /// Shows `toast` and returns an id to [`close`](Self::close) it with.
    #[must_use]
    pub fn open(&self, toast: Toast) -> u64 {
        let id = self.next.get_untracked();
        self.next.set(id + 1);
        self.shown.update(|shown| shown.push(Shown { id, toast }));
        id
    }

    pub fn close(&self, id: u64) {
        self.shown
            .update(|shown| shown.retain(|toast| toast.id != id));
    }

    fn card(&self, theme: &Theme, shown: &Shown) -> Widget {
        let toast = &shown.toast;
        let accent = match toast.variant {
            ToastVariant::Neutral => None,
            ToastVariant::Success => Some((Glyph::Check, theme.popover_foreground)),
            ToastVariant::Error => Some((Glyph::Close, theme.destructive_text())),
        };
        let mut lines: Vec<Widget> = vec![
            Text::new(toast.title.clone())
                .style(Theme::label(
                    accent.map_or(theme.popover_foreground, |(_, color)| color),
                ))
                .into(),
        ];
        lines.extend(toast.description.clone().map(|description| {
            Text::new(description)
                .style(Theme::text(theme.muted_foreground))
                .into()
        }));
        let text = Semantics::new(
            Column::new(lines)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(2.0),
        )
        .role(if toast.variant == ToastVariant::Error {
            SemanticRole::Alert
        } else {
            SemanticRole::Status
        })
        .live_region(true)
        .container(true);
        let mut row: Vec<Widget> = Vec::new();
        row.extend(accent.map(|(glyph, color)| icon(glyph, 16.0, color)));
        row.push(Expanded::new(text).into());
        let id = shown.id;
        row.extend(toast.action.clone().map(|(label, on_press)| {
            let toasts = self.clone();
            Button::new(label)
                .size(ButtonSize::Small)
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    toasts.close(id);
                    on_press();
                })
                .into()
        }));
        let toasts = self.clone();
        row.push(
            Button::icon("Close", |color| icon(Glyph::Close, 14.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || toasts.close(id))
                .into(),
        );
        Container::new()
            .padding(EdgeInsets::only(16.0, 10.0, 8.0, 10.0))
            .decoration(theme.popover_decoration())
            .child(Row::new(row).spacing(10.0))
            .into()
    }
}

/// Shows the toasts of a [`ToastHandle`] over `child`, usually the whole app,
/// in the bottom corner at the end of the text direction.
///
/// While the pointer is on the toasts none of them goes away; the wait starts
/// again when it leaves.
#[derive(Clone)]
pub struct Toaster {
    toasts: ToastHandle,
    child: Widget,
}

impl Toaster {
    #[must_use]
    pub fn new(toasts: ToastHandle, child: impl Into<Widget>) -> Self {
        Self {
            toasts,
            child: child.into(),
        }
    }

    fn stack(&self, hovered: &Signal<bool>, theme: &Theme) -> Widget {
        let paused = hovered.get();
        let cards = self.toasts.shown.get().into_iter().map(|shown| {
            let mut layers = vec![self.toasts.card(theme, &shown)];
            if let Some(duration) = shown.toast.duration.filter(|_| !paused) {
                layers.push(self.timer(shown.id, duration));
            }
            Widget::from(KeyedSubtree::new(
                ValueKey::new(shown.id),
                Stack::new(layers),
            ))
        });
        let (enter, exit) = (hovered.clone(), hovered.clone());
        let column = Column::new(cards)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        MouseRegion::new(Container::new().width(WIDTH).child(column))
            .on_enter(move |_| {
                enter.set(true);
            })
            .on_exit(move |_| {
                exit.set(false);
            })
            .into()
    }

    /// Nothing to see: closes the toast when its time is over.
    fn timer(&self, id: u64, duration: Duration) -> Widget {
        let toasts = self.toasts.clone();
        let timer = pause(duration, SizedBox::shrink(), move || toasts.close(id));
        Positioned::new(timer).left(0.0).top(0.0).into()
    }

    fn build(&self, hovered: &Signal<bool>, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let rtl = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let (toaster, hovered) = (self.clone(), hovered.clone());
        let stack = Builder::new(move |_| toaster.stack(&hovered, &theme));
        let corner = Positioned::new(stack).bottom(MARGIN);
        let corner = if rtl {
            corner.left(MARGIN)
        } else {
            corner.right(MARGIN)
        };
        Stack::new([self.child.clone(), corner.into()]).into()
    }
}

impl From<Toaster> for Widget {
    fn from(value: Toaster) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Signal::new(false),
            move |hovered, context| value.build(hovered, context),
            |_| {},
        )
    }
}
```
