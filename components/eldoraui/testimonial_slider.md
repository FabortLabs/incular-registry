# Testimonial slider

What people said, one after the other, with all their faces below.

```sh
cargo incular add eldoraui/testimonial_slider
```

- Works with incular 0.1.6
- Also adds: avatar, letters, motion, pressable, theme, timer

## Usage

```rust
use crate::ui::eldoraui::testimonial_slider::{Testimonial, TestimonialSlider};
use incular::prelude::*;

pub fn preview() -> Widget {
    TestimonialSlider::new(
        "What readers say",
        [
            Testimonial::new(
                "I finished it on the night train and missed my stop.",
                "Ines Costa",
                "Proofreader",
            ),
            Testimonial::new(
                "My students now argue about commas.",
                "Tomas Berg",
                "Teacher",
            ),
            Testimonial::new(
                "The chapter on silence is very short.",
                "Mei Lin",
                "Sound engineer",
            ),
        ],
    )
    .into()
}
```

## ui/eldoraui/testimonial_slider.rs

```rust
//! What people said, one after the other, with all their faces below.

use super::super::{
    avatar::Avatar, letters::position, motion::glide, pressable::Pressable, theme::Theme,
    timer::every,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct Testimonial {
    quote: String,
    name: String,
    role: String,
    face: Avatar,
}

impl Testimonial {
    #[must_use]
    pub fn new(quote: impl Into<String>, name: impl Into<String>, role: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            quote: quote.into(),
            role: role.into(),
            face: Avatar::new(name.clone()),
            name,
        }
    }

    /// Their picture. Without one, their initials are shown.
    #[must_use]
    pub fn face(mut self, face: Avatar) -> Self {
        self.face = face;
        self
    }

    /// Shows testimonial `index`, which is this one.
    fn button(&self, index: usize, local: &Local) -> Widget {
        const FACE: f32 = 48.0;
        let shown = local.shown.get();
        let choose = local.shown.clone();
        let face = self.face.clone().size(FACE);
        let button = Pressable::new(self.name.clone(), move |theme, _| {
            let ring = if index == shown {
                theme.primary
            } else {
                Color::TRANSPARENT
            };
            Container::new()
                .padding(EdgeInsets::all(3.0))
                .decoration(
                    BoxDecoration::new()
                        .border(Border::new(2.0, ring))
                        .border_radius(BorderRadius::circular(999.0)),
                )
                .child(ExcludeSemantics::new(face.clone()))
                .into()
        })
        .radius(29.0)
        .semantics(move |semantics| semantics.selected(index == shown))
        .on_press(move || {
            choose.set(index);
        });
        let button = Widget::from(button);
        // The shown face is in the middle of the row.
        let away = position(index) - position(shown);
        glide(away, away, Duration::from_millis(500), move |away: f32| {
            let far = away.abs().min(2.0);
            let face = Transform::scale(far.mul_add(-0.12, 1.0), button.clone());
            Opacity::new(far.mul_add(-0.3, 1.0), face).into()
        })
    }
}

/// It goes on by itself, but not while the pointer is on it.
#[derive(Clone)]
pub struct TestimonialSlider {
    label: String,
    testimonials: Rc<[Testimonial]>,
    period: Duration,
    height: f32,
}

#[derive(Clone)]
struct Local {
    shown: Signal<usize>,
    running: Signal<bool>,
}

impl TestimonialSlider {
    /// `label` is the accessible name, such as "What readers say".
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        testimonials: impl IntoIterator<Item = Testimonial>,
    ) -> Self {
        Self {
            label: label.into(),
            testimonials: testimonials.into_iter().collect(),
            period: Duration::from_secs(5),
            height: 130.0,
        }
    }

    /// How long each is shown. Defaults to 5 seconds.
    #[must_use]
    pub fn period(mut self, period: Duration) -> Self {
        self.period = period;
        self
    }

    /// The room for the longest quote. Defaults to 130.
    #[must_use]
    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let shown = local.shown.get();
        let quote = self.testimonials.get(shown).map(|said| {
            let words = Column::new([
                Text::new(format!("“{}”", said.quote))
                    .style(Theme::title(theme.foreground).font_size(18.0))
                    .align(TextAlign::Center),
                Text::new(said.name.clone()).style(Theme::label(theme.foreground)),
                Text::new(said.role.clone()).style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
            let coming = glide(0.0, 1.0, Duration::from_millis(400), move |part: f32| {
                let below = Offset::new(0.0, (1.0 - part) * 12.0);
                Opacity::new(part, Transform::translation(below, words.clone())).into()
            });
            KeyedSubtree::new(ValueKey::new(shown), coming)
        });
        let quote = SizedBox::new()
            .height(self.height)
            .child(Stack::new(quote).alignment(Alignment::CENTER));
        let faces = self.testimonials.iter().enumerate();
        let faces = Row::new(faces.map(|(index, said)| said.button(index, local)))
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let all = Column::new([Widget::from(quote), faces.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        let (enter, leave) = (local.running.clone(), local.running.clone());
        let all = MouseRegion::new(all)
            .on_enter(move |_| {
                enter.set(false);
            })
            .on_exit(move |_| {
                leave.set(true);
            });
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<TestimonialSlider> for Widget {
    fn from(value: TestimonialSlider) -> Self {
        let local = || Local {
            shown: Signal::new(0),
            running: Signal::new(true),
        };
        Self::with_mounted_value(local, move |local, _| {
            let (own, state) = (value.clone(), local.clone());
            let shown = Builder::new(move |context| own.build(&state, &Theme::of(context)));
            let (next, count) = (local.shown.clone(), value.testimonials.len().max(1));
            let tick = move || next.update(|shown| *shown = (*shown + 1) % count);
            every(value.period, local.running.clone(), tick, shown)
        })
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
