# Radio group

Round, sunken radio buttons.

```sh
cargo incular add react95/radio_group
```

- Works with incular 0.1.6
- Also adds: drawing, pressable, react95/classic, roving, roving_group, theme

## Usage

```rust
use crate::ui::react95::{radio_group::RadioGroup, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let options = [
        ("off", "Shut down the computer"),
        ("restart", "Restart the computer"),
        ("sign out", "Sign in as someone else"),
    ];
    let group = RadioGroup::new("What to do", Signal::new("off"), options);
    Window::new("Shut down", group).into()
}
```

## ui/react95/radio_group.rs

```rust
//! Round, sunken radio buttons.

use super::{
    super::{
        drawing::{bounds, drawing},
        pressable::{Interaction, Pressable},
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        theme::Theme,
    },
    classic::Classic,
};
use incular::prelude::*;
use std::{f32::consts::PI, rc::Rc};

/// Exactly one of a few options. The selection is a signal you own.
#[derive(Clone)]
pub struct RadioGroup<T> {
    label: String,
    selected: Signal<T>,
    options: Rc<[(T, String)]>,
}

impl<T: Clone + PartialEq + 'static> RadioGroup<T> {
    /// `label` names the group for assistive technology.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        selected: Signal<T>,
        options: impl IntoIterator<Item = (T, impl Into<String>)>,
    ) -> Self {
        Self {
            label: label.into(),
            selected,
            options: options
                .into_iter()
                .map(|(value, label)| (value, label.into()))
                .collect(),
        }
    }

    fn build(&self) -> Widget {
        let current = self.selected.get();
        let selected = self.options.iter().position(|(value, _)| *value == current);
        let choices = self.options.iter().map(|(value, label)| {
            let (signal, value, label) = (self.selected.clone(), value.clone(), label.clone());
            Choice {
                enabled: true,
                control: Rc::new(move |selected| control(&label, selected)),
                on_select: Rc::new(move || {
                    signal.set(value.clone());
                }),
            }
        });
        let group = RovingGroup::new(Direction::Vertical, choices, selected, |controls| {
            Column::new(controls)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0)
                .into()
        });
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn control(label: &str, selected: bool) -> Pressable {
    let text = label.to_owned();
    Pressable::new(label, move |theme, state| {
        draw(theme, &text, selected, state)
    })
    .radius(0.0)
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(selected))
}

fn draw(theme: &Theme, label: &str, selected: bool, state: Interaction) -> Widget {
    const SIZE: f32 = 20.0;
    let classic = Classic::of(theme);
    let button = drawing(
        Size::new(SIZE, SIZE),
        Button {
            classic,
            selected,
            pressed: state.pressed,
        },
        paint,
    );
    let text = Text::new(label).style(Theme::text(classic.text));
    let row = Row::new([button, Flexible::new(text).into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
    Padding::new(EdgeInsets::symmetric(0.0, 2.0), row).into()
}

#[derive(PartialEq)]
struct Button {
    classic: Classic,
    selected: bool,
    pressed: bool,
}

fn paint(button: &Button, canvas: &mut Canvas, size: Size) {
    const LINE: f32 = 2.0;
    let classic = &button.classic;
    let middle = Offset::new(size.width / 2.0, size.height / 2.0);
    let fill = if button.pressed {
        classic.face
    } else {
        classic.canvas
    };
    canvas.draw_circle(middle, size.width / 2.0 - LINE, &Paint::new().color(fill));
    // Each ring is shaded at the top left and lit at the bottom right.
    for (inset, shaded, lit) in [
        (LINE / 2.0, classic.dark, classic.lightest),
        (LINE * 1.5, classic.darkest, classic.light),
    ] {
        for (start, color) in [(PI * 0.75, shaded), (-PI * 0.25, lit)] {
            let paint = Paint::new().color(color).stroke().stroke_width(LINE);
            canvas.draw_arc(bounds(size, inset), start, PI, false, &paint);
        }
    }
    if button.selected {
        canvas.draw_circle(middle, 3.0, &Paint::new().color(classic.text));
    }
}

impl<T: Clone + PartialEq + 'static> From<RadioGroup<T>> for Widget {
    fn from(value: RadioGroup<T>) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}

// Adapted from React95, <https://github.com/arturbien/React95>, under the MIT License:
//
// Copyright (c) 2019 Artur Bień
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
