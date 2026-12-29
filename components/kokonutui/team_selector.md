# Team selector

Picks how many seats a team has, with a face for each.

```sh
cargo incular add kokonutui/team_selector
```

- Works with incular 0.1.6
- Also adds: avatar, button, icon, letters, motion, theme

## Usage

```rust
use crate::ui::kokonutui::team_selector::TeamSelector;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(4),
        |seats, _| {
            let people = [
                "Ines Duarte",
                "Tom Brandt",
                "Aiko Mori",
                "Sam Okafor",
                "Lena Fischer",
            ];
            TeamSelector::new("How large is the team?", seats.clone(), people)
                .most(8)
                .into()
        },
    )
}
```

## ui/kokonutui/team_selector.rs

```rust
//! Picks how many seats a team has, with a face for each.

use super::super::{
    avatar::Avatar,
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    letters::position,
    motion::glide,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{rc::Rc, time::Duration};

/// Seats that nobody has yet are empty circles.
#[derive(Clone)]
pub struct TeamSelector {
    label: String,
    seats: Signal<usize>,
    people: Rc<[String]>,
    most: usize,
}

impl TeamSelector {
    /// `people` are the names of those who are in the team already.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        seats: Signal<usize>,
        people: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            label: label.into(),
            seats,
            people: people.into_iter().map(Into::into).collect(),
            most: 12,
        }
    }

    /// Defaults to 12.
    #[must_use]
    pub const fn most(mut self, most: usize) -> Self {
        self.most = most;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const FACE: f32 = 44.0;
        const STEP: f32 = 35.0;
        let seats = self.seats.get().clamp(1, self.most);
        let quick = Duration::from_millis(300);
        let faces = (0..self.most).map(|index| {
            let face: Widget = self.people.get(index).map_or_else(
                || {
                    Container::new()
                        .width(FACE - 4.0)
                        .height(FACE - 4.0)
                        .alignment(Alignment::CENTER)
                        .decoration(
                            BoxDecoration::new()
                                .color(theme.muted)
                                .border(Border::new(1.0, theme.input))
                                .border_radius(BorderRadius::circular(FACE / 2.0)),
                        )
                        .child(
                            Text::new((index + 1).to_string())
                                .style(Theme::small(theme.muted_foreground)),
                        )
                        .into()
                },
                |name| Avatar::new(name.clone()).size(FACE - 4.0).into(),
            );
            // An edge that sets it off from the one before.
            let face = Container::new()
                .padding(EdgeInsets::all(2.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.background)
                        .border_radius(BorderRadius::circular(FACE / 2.0)),
                )
                .child(face);
            let goal = if index < seats { 1.0 } else { 0.0 };
            let face = Widget::from(face);
            let face = glide(goal, goal, quick, move |size: f32| {
                Transform::scale(
                    size.max(0.001),
                    Opacity::new(size.clamp(0.0, 1.0), face.clone()),
                )
                .into()
            });
            Widget::from(Positioned::new(face).left(position(index) * STEP).top(0.0))
        });
        let faces: Vec<Widget> = faces.collect();
        let all = position(self.most).mul_add(STEP, FACE - STEP);
        let taken = position(seats).mul_add(STEP, FACE - STEP);
        // The faces stay in the middle.
        let shift = (all - taken) / 2.0;
        let faces = glide(shift, shift, quick, move |shift| {
            let faces = Stack::new(faces.clone()).clip_behavior(Clip::None);
            let faces = SizedBox::new().width(all).height(FACE).child(faces);
            Transform::translation(Offset::new(shift, 0.0), faces).into()
        });
        let step = |label: &str, glyph: Glyph, to: usize| {
            let on = to >= 1 && to <= self.most;
            let seats = self.seats.clone();
            Button::icon(label, move |color| icon(glyph, 14.0, color))
                .variant(ButtonVariant::Outline)
                .enabled(on)
                .on_press(move || {
                    seats.set(to);
                })
        };
        let words = match seats {
            1 => "1 person".to_owned(),
            count => format!("{count} people"),
        };
        let words = Text::new(words).style(Theme::label(theme.foreground));
        let words = Semantics::new(words).live_region(true);
        let words = SizedBox::new()
            .width(90.0)
            .child(Center::new(words).height_factor(1.0));
        let steps = Row::new([
            step("Fewer seats", Glyph::Minus, seats - 1).into(),
            Widget::from(words),
            step("More seats", Glyph::Plus, seats + 1).into(),
        ])
        .main_axis_size(MainAxisSize::Min);
        let label = Text::new(self.label.clone()).style(Theme::text(theme.muted_foreground));
        Column::new([label.into(), faces, steps.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    }
}

impl From<TeamSelector> for Widget {
    fn from(value: TeamSelector) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
