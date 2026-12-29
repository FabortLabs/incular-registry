# Animated background

A row of options with a highlight that glides to the one chosen.

```sh
cargo incular add motionprimitives/animated_background
```

- Works with incular 0.1.6
- Also adds: letters, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::motionprimitives::animated_background::AnimatedBackground;
use incular::prelude::*;

pub fn preview() -> Widget {
    let view = Signal::new(1);
    SizedBox::new()
        .width(360.0)
        .child(AnimatedBackground::new(
            "Period",
            view,
            ["Day", "Week", "Month", "Year"],
        ))
        .into()
}
```

## Examples

### Follows the pointer

```rust
use crate::ui::motionprimitives::animated_background::AnimatedBackground;
use incular::prelude::*;

pub fn follow() -> Widget {
    let tabs = AnimatedBackground::new("Section", Signal::new(0), ["Home", "Work", "About"])
        .follow_pointer(true);
    SizedBox::new().width(300.0).child(tabs).into()
}
```

## ui/motionprimitives/animated_background.rs

```rust
//! A row of options with a highlight that glides to the one chosen.

use super::super::{
    letters::position,
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::{prelude::*, widgets::AnimatedAlign};
use std::{rc::Rc, time::Duration};

/// Options of equal width, bound to a signal with the number of the chosen
/// one.
#[derive(Clone)]
pub struct AnimatedBackground {
    label: String,
    selected: Signal<usize>,
    options: Rc<[String]>,
    follow: bool,
}

impl AnimatedBackground {
    /// `label` is the accessible name of the row.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<usize>,
        options: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            options: options.into_iter().map(Into::into).collect(),
            follow: false,
        }
    }

    /// Lets the highlight follow the pointer, and go back when it leaves.
    #[must_use]
    pub fn follow_pointer(mut self, follow: bool) -> Self {
        self.follow = follow;
        self
    }

    fn build(&self, hovered: &Signal<Option<usize>>, theme: &Theme) -> Widget {
        let selected = self.selected.get();
        let last = self.options.len().saturating_sub(1);
        let lit = hovered.get().filter(|_| self.follow).unwrap_or(selected);
        let place = position(lit.min(last)) / position(last.max(1));
        let highlight = Container::new().decoration(
            BoxDecoration::new()
                .color(theme.background)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(theme.radius - 2.0)),
        );
        let share = 1.0 / position(last + 1);
        let gliding = AnimatedAlign::new(
            AlignmentDirectional::new(place.mul_add(2.0, -1.0), 0.0),
            Duration::from_millis(200),
            FractionallySizedBox::new(highlight)
                .width_factor(share)
                .height_factor(1.0),
        );

        let choices = self.options.iter().enumerate().map(|(index, option)| {
            let (option, signal) = (option.clone(), self.selected.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |_| control(&option, index == lit, index == selected)),
                on_select: Rc::new(move || {
                    signal.set(index);
                }),
            }
        });
        let hovered = hovered.clone();
        let row = RovingGroup::new(
            Direction::Horizontal,
            choices,
            Some(selected).filter(|selected| *selected <= last),
            move |controls| {
                let cells = controls.into_iter().enumerate().map(|(index, control)| {
                    let hovered = hovered.clone();
                    let watched = MouseRegion::new(control).on_enter(move |_| {
                        hovered.set(Some(index));
                    });
                    Expanded::new(watched)
                });
                let hovered = hovered.clone();
                MouseRegion::new(Row::new(cells))
                    .on_exit(move |_| {
                        hovered.set(None);
                    })
                    .into()
            },
        );
        let layers: [Widget; 2] = [
            Positioned::new(gliding)
                .left(0.0)
                .top(0.0)
                .right(0.0)
                .bottom(0.0)
                .into(),
            row.into(),
        ];
        let bar = Container::new()
            .padding(EdgeInsets::all(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius + 2.0)),
            )
            .child(Stack::new(layers));
        Semantics::new(bar)
            .role(SemanticRole::RadioGroup)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn control(option: &str, lit: bool, selected: bool) -> Pressable {
    let text = option.to_owned();
    Pressable::new(option, move |theme, state| {
        let color = if lit || state.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        Container::new()
            .height(32.0)
            .padding(EdgeInsets::symmetric(8.0, 0.0))
            .alignment(Alignment::CENTER)
            .child(
                Text::new(text.clone())
                    .style(Theme::label(color))
                    .max_lines(Some(1)),
            )
            .into()
    })
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(selected))
}

impl From<AnimatedBackground> for Widget {
    fn from(value: AnimatedBackground) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |hovered, context| value.build(hovered, &Theme::of(context)),
        )
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
