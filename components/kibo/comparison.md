# Comparison

Two versions of a picture with a divider to drag between them.

```sh
cargo incular add kibo/comparison
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::kibo::comparison::Comparison;
use incular::prelude::*;

pub fn preview() -> Widget {
    let photo = |colors: [Color; 2]| {
        let hills = Container::new().height(110.0).color(colors[1]);
        Container::new()
            .color(colors[0])
            .alignment(Alignment::BOTTOM_CENTER)
            .child(hills)
    };
    let before = photo([
        Color::rgba(203, 213, 225, 255),
        Color::rgba(71, 85, 105, 255),
    ]);
    let after = photo([
        Color::rgba(125, 211, 252, 255),
        Color::rgba(22, 163, 74, 255),
    ]);
    let position = Signal::new(0.5);
    let comparison = Comparison::new("Compare the colours", position, before, after);
    SizedBox::new()
        .width(360.0)
        .height(220.0)
        .child(comparison)
        .into()
}
```

## ui/kibo/comparison.rs

```rust
//! Two versions of a picture with a divider to drag between them.

use super::super::theme::Theme;
use incular::{
    config::StackFit,
    gestures::KeyEventResult,
    prelude::*,
    widgets::{BuildContext, ExcludeSemantics, HitTestBehavior},
};
use std::rc::Rc;

/// Both pictures fill the same box, which the parent must bound. The arrow
/// keys, Home and End move the divider too.
#[derive(Clone)]
pub struct Comparison {
    label: String,
    position: Signal<f32>,
    before: Widget,
    after: Widget,
}

impl Comparison {
    /// `position` is how much of `before` shows, from 0 to 1.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        position: Signal<f32>,
        before: impl Into<Widget>,
        after: impl Into<Widget>,
    ) -> Self {
        Self {
            label: label.into(),
            position,
            before: before.into(),
            after: after.into(),
        }
    }

    fn build(&self, focus: &FocusNode, context: &BuildContext<'_>) -> Widget {
        const STEP: f32 = 0.05;
        let theme = Theme::of(context);
        let position = self.position.get().clamp(0.0, 1.0);
        let move_by = |step: f32| {
            let signal = self.position.clone();
            move || {
                signal.set((signal.get_untracked() + step).clamp(0.0, 1.0));
            }
        };
        let (left, right) = (move_by(-STEP), move_by(STEP));
        let signal = self.position.clone();
        let picture = Focus::new(self.picture(theme, position, focus))
            .node(focus.clone())
            .include_semantics(false)
            .on_key_event(move |_, event| {
                if !event.state.is_down() {
                    return KeyEventResult::Ignored;
                }
                match event.code {
                    Code::ArrowLeft | Code::ArrowDown => left(),
                    Code::ArrowRight | Code::ArrowUp => right(),
                    Code::Home => {
                        signal.set(0.0);
                    }
                    Code::End => {
                        signal.set(1.0);
                    }
                    _ => return KeyEventResult::Ignored,
                }
                KeyEventResult::Handled
            });
        let percent = f64::from((position * 100.0).round());
        Semantics::new(picture)
            .role(SemanticRole::Slider)
            .label(self.label.clone())
            .value(format!("{percent}%"))
            .numeric_range(0.0, 100.0)
            .numeric_value(percent)
            .focusable(true)
            .focused(focus.has_focus())
            .on_increase(move_by(STEP))
            .on_decrease(move_by(-STEP))
            .into()
    }

    fn picture(&self, theme: Theme, position: f32, focus: &FocusNode) -> Widget {
        let (before, after) = (self.before.clone(), self.after.clone());
        let (signal, focus) = (self.position.clone(), focus.clone());
        LayoutBuilder::new(move |_, constraints| {
            let width = constraints.max_width().max(1.0);
            let split = width * position;
            let layers = Stack::new([
                after.clone(),
                Positioned::new(ClipRect::new(
                    OverflowBox::new(before.clone())
                        .alignment(Alignment::CENTER_LEFT)
                        .min_width(width)
                        .max_width(width),
                ))
                .left(0.0)
                .top(0.0)
                .bottom(0.0)
                .width(split)
                .into(),
                Positioned::new(handle(&theme))
                    .left(split - HANDLE / 2.0)
                    .top(0.0)
                    .bottom(0.0)
                    .width(HANDLE)
                    .into(),
            ])
            .fit(StackFit::Expand);
            let place: Rc<dyn Fn(Offset)> = {
                let signal = signal.clone();
                Rc::new(move |at: Offset| {
                    signal.set((at.x / width).clamp(0.0, 1.0));
                })
            };
            let (down, start, update) = (place.clone(), place.clone(), place);
            let (tapped, dragged) = (focus.clone(), focus.clone());
            MouseRegion::new(
                GestureDetector::new(ExcludeSemantics::new(layers))
                    .behavior(HitTestBehavior::Opaque)
                    .exclude_from_semantics(true)
                    .on_tap_down(move |details| {
                        tapped.request_focus();
                        down(details.local_position);
                    })
                    .on_horizontal_drag_start(move |details| {
                        dragged.request_focus();
                        start(details.local_position);
                    })
                    .on_horizontal_drag_update(move |details| update(details.local_position)),
            )
            .cursor(MouseCursor::ResizeHorizontal)
            .into()
        })
        .into()
    }
}

const HANDLE: f32 = 28.0;

fn handle(theme: &Theme) -> Widget {
    let line = Center::new(Container::new().width(2.0).color(theme.background));
    let grip = Container::new()
        .width(HANDLE)
        .height(HANDLE)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(theme.background)
                .border(Border::new(1.0, theme.input))
                .border_radius(BorderRadius::circular(HANDLE / 2.0)),
        )
        .child(
            Row::new([0, 1].map(|_| {
                Container::new()
                    .width(2.0)
                    .height(10.0)
                    .color(theme.foreground)
            }))
            .main_axis_size(MainAxisSize::Min)
            .spacing(3.0),
        );
    Stack::new([line.into(), Widget::from(grip)])
        .alignment(Alignment::CENTER)
        .into()
}

impl From<Comparison> for Widget {
    fn from(value: Comparison) -> Self {
        Self::with_mounted_value(FocusNode::new, move |focus, context| {
            value.build(focus, context)
        })
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
