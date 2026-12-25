# Resizable

Two panes with a handle between them that shares out the space.

```sh
cargo incular add resizable
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::{resizable::Resizable, theme::Theme};
use incular::prelude::*;

fn pane(title: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Center::new(Text::new(title).style(Theme::label(theme.foreground))).into()
    })
    .into()
}

pub fn preview() -> Widget {
    let fraction = Signal::new(0.35);
    Container::new()
        .width(400.0)
        .height(200.0)
        .child(Resizable::new(
            "Sidebar width",
            fraction,
            pane("Sidebar"),
            pane("Content"),
        ))
        .into()
}
```

## Examples

### Vertical

One above the other.

```rust
use crate::ui::{resizable::Resizable, theme::Theme};
use incular::prelude::*;

fn pane(title: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Center::new(Text::new(title).style(Theme::label(theme.foreground))).into()
    })
    .into()
}

pub fn vertical() -> Widget {
    let split = Resizable::new(
        "Editor height",
        Signal::new(0.6),
        pane("Editor"),
        pane("Terminal"),
    )
    .vertical();
    SizedBox::new()
        .width(400.0)
        .height(220.0)
        .child(split)
        .into()
}
```

### Smallest sizes

Neither side gets smaller than `minimum`, in pixels.

```rust
use crate::ui::{resizable::Resizable, theme::Theme};
use incular::prelude::*;

fn pane(title: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Center::new(Text::new(title).style(Theme::label(theme.foreground))).into()
    })
    .into()
}

pub fn minimum() -> Widget {
    let split = Resizable::new(
        "List width",
        Signal::new(0.5),
        pane("At least 120"),
        pane("At least 160"),
    )
    .minimum(120.0, 160.0);
    SizedBox::new()
        .width(400.0)
        .height(160.0)
        .child(split)
        .into()
}
```

## ui/resizable.rs

```rust
//! Two panes with a handle between them that shares out the space.

use super::{
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, HitTestBehavior},
};
use std::rc::Rc;

/// The handle's thickness: enough to grab.
const HANDLE: f32 = 24.0;
/// What one press of an arrow key moves.
const STEP: f32 = 0.05;

/// Two panes that fill the space they get, split at a signal you own: the
/// first pane's part of the space, from 0 to 1.
///
/// Drag the handle, or focus it and use the arrow keys, Home and End.
#[derive(Clone)]
pub struct Resizable {
    label: String,
    fraction: Signal<f32>,
    first: Widget,
    second: Widget,
    axis: Axis,
    minimum: [f32; 2],
    on_change: Option<Rc<dyn Fn(f32)>>,
}

/// The nearest fraction to `wanted` that leaves both panes their minimum of
/// the `room` they share. When there is no room for both, they get parts in
/// proportion to their minimums.
#[must_use]
pub fn limit(wanted: f32, room: f32, minimum: [f32; 2]) -> f32 {
    let [first, second] = minimum;
    if room <= first + second {
        let total = first + second;
        return if total > 0.0 { first / total } else { 0.5 };
    }
    wanted.min(1.0 - second / room).max(first / room)
}

impl Resizable {
    /// `label` is the accessible name of the handle, such as "Sidebar width".
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        fraction: Signal<f32>,
        first: impl Into<Widget>,
        second: impl Into<Widget>,
    ) -> Self {
        Self {
            label: label.into(),
            fraction,
            first: first.into(),
            second: second.into(),
            axis: Axis::Horizontal,
            minimum: [80.0, 80.0],
            on_change: None,
        }
    }

    /// Puts the second pane under the first instead of beside it.
    #[must_use]
    pub fn vertical(mut self) -> Self {
        self.axis = Axis::Vertical;
        self
    }

    /// The least width, or height when vertical, of each pane. Defaults to 80.
    #[must_use]
    pub fn minimum(mut self, first: f32, second: f32) -> Self {
        self.minimum = [first, second];
        self
    }

    /// Called with the new fraction after the user changes it.
    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(f32) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn move_to(&self, wanted: f32, room: f32) {
        let fraction = limit(wanted, room, self.minimum);
        if (fraction - self.fraction.get_untracked()).abs() > f32::EPSILON {
            self.fraction.set(fraction);
            if let Some(on_change) = &self.on_change {
                on_change(fraction);
            }
        }
    }

    fn build(&self, context: &BuildContext<'_>, size: Size) -> Widget {
        let horizontal = self.axis == Axis::Horizontal;
        let rtl = horizontal && Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let length = if horizontal { size.width } else { size.height };
        let room = (length - HANDLE).max(1.0);
        let fraction = limit(self.fraction.get(), room, self.minimum);
        let extent = room * fraction;
        let first = Container::new().child(self.first.clone());
        let first = if horizontal {
            first.width(extent)
        } else {
            first.height(extent)
        };
        let children = [
            first.into(),
            self.handle(fraction, room, rtl),
            Expanded::new(self.second.clone()).into(),
        ];
        if horizontal {
            Row::new(children)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        } else {
            Column::new(children)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        }
    }

    fn handle(&self, fraction: f32, room: f32, rtl: bool) -> Widget {
        let horizontal = self.axis == Axis::Horizontal;
        let (key, more, less) = (self.clone(), self.clone(), self.clone());
        let percent = format!("{:.0}%", fraction * 100.0);
        let bar = Pressable::new(self.label.clone(), move |theme, state| {
            line(theme, state, horizontal)
        })
        .on_key(move |event| {
            let (forward, back) = match (horizontal, rtl) {
                (true, false) => (Code::ArrowRight, Code::ArrowLeft),
                (true, true) => (Code::ArrowLeft, Code::ArrowRight),
                (false, _) => (Code::ArrowDown, Code::ArrowUp),
            };
            let wanted = match event.code {
                code if code == forward => fraction + STEP,
                code if code == back => fraction - STEP,
                Code::Home => 0.0,
                Code::End => 1.0,
                _ => return false,
            };
            key.move_to(wanted, room);
            true
        })
        .semantics(move |semantics| {
            let (more, less) = (more.clone(), less.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(percent.clone())
                .on_increase(move || more.move_to(fraction + STEP, room))
                .on_decrease(move || less.move_to(fraction - STEP, room))
        });
        let drag = self.clone();
        let moved = move |delta: f32| {
            let delta = if rtl { -delta } else { delta };
            let now = drag.fraction.get_untracked();
            drag.move_to(now + delta / room, room);
        };
        let gesture = GestureDetector::new(bar)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true);
        if horizontal {
            gesture
                .on_horizontal_drag_update(move |details| moved(details.delta.x))
                .into()
        } else {
            gesture
                .on_vertical_drag_update(move |details| moved(details.delta.y))
                .into()
        }
    }
}

/// The line between the panes, with a grip in the middle.
fn line(theme: &Theme, state: Interaction, horizontal: bool) -> Widget {
    let active = state.hovered || state.pressed || state.focus_visible;
    let color = if active { theme.ring } else { theme.border };
    let grip = BoxDecoration::new()
        .color(color)
        .border_radius(BorderRadius::circular(3.0));
    let (area, line, grip) = if horizontal {
        (
            Container::new().width(HANDLE),
            Container::new().width(1.0).color(color),
            Container::new().width(6.0).height(28.0).decoration(grip),
        )
    } else {
        (
            Container::new().height(HANDLE),
            Container::new().height(1.0).color(color),
            Container::new().width(28.0).height(6.0).decoration(grip),
        )
    };
    area.alignment(Alignment::CENTER)
        .child(
            Stack::new([Widget::from(Center::new(line)), Center::new(grip).into()])
                .alignment(Alignment::CENTER),
        )
        .into()
}

impl From<Resizable> for Widget {
    fn from(value: Resizable) -> Self {
        LayoutBuilder::new(move |context, constraints| {
            value.build(
                context,
                Size::new(constraints.max_width(), constraints.max_height()),
            )
        })
        .into()
    }
}
```
