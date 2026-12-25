# Intro disclosure

A dialog that shows what is new, step by step.

```sh
cargo incular add cult/intro_disclosure
```

- Works with incular 0.1.6
- Also adds: button, dialog, motionprimitives/transition_panel, theme

## Usage

```rust
use crate::ui::{
    button::Button, cult::intro_disclosure::{IntroDisclosure, IntroStep},
    icons::lucide, theme::Theme, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let steps = [
        (
            "Folders",
            "Drag a page onto another to put it inside.",
            lucide::FOLDER,
        ),
        (
            "Reminders",
            "Write a date anywhere, and it finds you.",
            lucide::BELL,
        ),
        (
            "Locks",
            "Close a page that nobody should change.",
            lucide::LOCK,
        ),
    ];
    let steps = steps.map(|(title, text, icon)| {
        let picture = Builder::new(move |context| {
            let theme = Theme::of(context);
            Container::new()
                .color(theme.muted)
                .child(Center::new(vector(icon, 56.0, theme.primary)))
                .into()
        });
        IntroStep::new(title, text).picture(picture)
    });
    let open = Signal::new(false);
    let press = open.clone();
    let button = Button::new("What is new").on_press(move || {
        press.set(true);
    });
    let intro = IntroDisclosure::new("What is new", open, steps);
    Stack::new([Widget::from(button), intro.into()]).into()
}
```

Its icons: `cargo incular add icons/lucide/bell icons/lucide/folder icons/lucide/lock`

## ui/cult/intro_disclosure.rs

```rust
//! A dialog that shows what is new, step by step.

use super::super::{
    button::{Button, ButtonVariant},
    dialog::Dialog,
    motionprimitives::transition_panel::TransitionPanel,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// A step of an [`IntroDisclosure`].
#[derive(Clone)]
pub struct IntroStep {
    title: String,
    text: String,
    picture: Option<Widget>,
}

impl IntroStep {
    #[must_use]
    pub fn new(title: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            picture: None,
        }
    }

    /// Something over the words, 140 high.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    fn draw(&self, theme: &Theme) -> Widget {
        let radius = theme.radius;
        let picture: Option<Widget> = self.picture.clone().map(|picture| {
            let picture = SizedBox::new().height(140.0).child(picture);
            ClipRRect::new(radius, picture).into()
        });
        let texts = [
            Text::new(self.title.clone())
                .style(Theme::label(theme.popover_foreground))
                .into(),
            Text::new(self.text.clone())
                .style(Theme::text(theme.muted_foreground))
                .into(),
        ];
        Column::new(picture.into_iter().chain(texts).collect::<Vec<Widget>>())
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .into()
    }
}

/// It goes when the last step is done, or when it is skipped.
#[derive(Clone)]
pub struct IntroDisclosure {
    title: String,
    open: Signal<bool>,
    steps: Rc<[IntroStep]>,
    on_done: Option<Rc<dyn Fn()>>,
}

impl IntroDisclosure {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        open: Signal<bool>,
        steps: impl IntoIterator<Item = IntroStep>,
    ) -> Self {
        Self {
            title: title.into(),
            open,
            steps: steps.into_iter().collect(),
            on_done: None,
        }
    }

    /// Called when it was seen or skipped, such as to not show it again.
    #[must_use]
    pub fn on_done(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_done = Some(Rc::new(callback));
        self
    }

    fn dots(&self, shown: usize, theme: &Theme) -> Widget {
        let dots = (0..self.steps.len()).map(|index| {
            let color = if index == shown {
                theme.primary
            } else {
                theme.border
            };
            Container::new()
                .width(if index == shown { 16.0 } else { 6.0 })
                .height(6.0)
                .decoration(
                    BoxDecoration::new()
                        .color(color)
                        .border_radius(BorderRadius::circular(3.0)),
                )
        });
        let dots = Row::new(dots)
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        Semantics::new(dots)
            .label(format!("Step {} of {}", shown + 1, self.steps.len()))
            .live_region(true)
            .into()
    }

    fn build(&self, shown: &Signal<usize>, theme: &Theme) -> Widget {
        let now = shown.get();
        let steps = self.steps.clone();
        let inner = *theme;
        let panel = TransitionPanel::new(shown.clone(), move |index| {
            let step = steps.get(index);
            step.map_or_else(|| SizedBox::shrink().into(), |step| step.draw(&inner))
        });
        let is_last = now + 1 >= self.steps.len();
        let (next, own) = (shown.clone(), self.clone());
        let done = move || {
            own.open.set(false);
            if let Some(on_done) = &own.on_done {
                on_done();
            }
        };
        let skip = done.clone();
        let back = shown.clone();
        let mut buttons = vec![
            if now == 0 {
                Button::new("Skip").on_press(skip)
            } else {
                Button::new("Back").on_press(move || {
                    back.set(now - 1);
                })
            }
            .variant(ButtonVariant::Ghost),
        ];
        buttons.push(
            Button::new(if is_last { "Done" } else { "Next" }).on_press(move || {
                if is_last {
                    done();
                } else {
                    next.set(now + 1);
                }
            }),
        );
        let buttons = Row::new(buttons)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let foot = Row::new([
            Widget::from(Expanded::new(Align::new(
                Alignment::CENTER_LEFT,
                self.dots(now, theme),
            ))),
            buttons.into(),
        ]);
        Column::new([Widget::from(panel), foot.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0)
            .into()
    }
}

impl From<IntroDisclosure> for Widget {
    fn from(value: IntroDisclosure) -> Self {
        let (title, open) = (value.title.clone(), value.open.clone());
        Dialog::new(title, open)
            .content(move |_| {
                let value = value.clone();
                Self::with_mounted_value(
                    || Signal::new(0),
                    move |shown, context| value.build(shown, &Theme::of(context)),
                )
            })
            .into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
