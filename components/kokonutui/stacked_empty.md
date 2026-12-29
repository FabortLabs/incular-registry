# Stacked empty

Says that there is nothing yet, under three cards that fan out.

```sh
cargo incular add kokonutui/stacked_empty
```

- Works with incular 0.1.6
- Also adds: fancy/hovering, motion, theme

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    kokonutui::stacked_empty::StackedEmpty,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    StackedEmpty::new(
        "No posts yet",
        "Write one and send it to all of your accounts.",
        |color| icon(Glyph::Plus, 16.0, color),
    )
    .action(Button::new("New post").size(ButtonSize::Small))
    .action(
        Button::new("Import")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small),
    )
    .into()
}
```

## ui/kokonutui/stacked_empty.rs

```rust
//! Says that there is nothing yet, under three cards that fan out.

use super::super::fancy::hovering::hovering;
use super::super::{
    motion::glide,
    theme::{Theme, hex},
};
use incular::{config::Clip, prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

type Icon = Rc<dyn Fn(Color) -> Widget>;

#[derive(Clone)]
pub struct StackedEmpty {
    title: String,
    text: String,
    icon: Icon,
    actions: Vec<Widget>,
}

impl StackedEmpty {
    /// `icon` is drawn 16 high in the given color.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            icon: Rc::new(icon),
            actions: Vec::new(),
        }
    }

    /// A button below the text.
    #[must_use]
    pub fn action(mut self, button: impl Into<Widget>) -> Self {
        self.actions.push(button.into());
        self
    }

    /// The cards, spread by `out` from 0 to 1.
    fn cards(&self, theme: &Theme, out: f32) -> Widget {
        let card = |width: f32, height: f32, fill: Color| {
            Container::new().width(width).height(height).decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(12.0)),
            )
        };
        let behind = |side: f32| -> Widget {
            let turn = side * out.mul_add(0.06, 0.1);
            let card = Transform::rotation(turn, card(128.0, 78.0, theme.muted));
            let middle = side.mul_add(out.mul_add(5.0, 36.0), 104.0);
            Positioned::new(card).left(middle - 64.0).top(16.0).into()
        };
        let blank = |width: f32| {
            Container::new().width(width).height(8.0).decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(4.0)),
            )
        };
        let tile = Container::new()
            .width(32.0)
            .height(32.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(hex(0x0025_63eb))
                    .border_radius(BorderRadius::circular(8.0)),
            )
            .child((self.icon)(Color::WHITE));
        let lines = Column::new([blank(80.0), blank(48.0)])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(6.0);
        let inside = Column::new([Widget::from(tile), lines.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let front = card(144.0, 96.0, theme.background)
            .padding(EdgeInsets::all(12.0))
            .child(inside);
        let front = Positioned::new(front).left(32.0).top(out * -3.0).into();
        SizedBox::new()
            .width(208.0)
            .height(104.0)
            .child(Stack::new([behind(-1.0), behind(1.0), front]).clip_behavior(Clip::None))
            .into()
    }

    fn build(&self, changes: usize, theme: &Theme) -> Widget {
        let out = if changes % 2 == 1 { 1.0 } else { 0.0 };
        let (own, colors) = (self.clone(), *theme);
        let cards = glide(out, out, Duration::from_millis(260), move |out| {
            own.cards(&colors, out)
        });
        let title =
            Text::new(self.title.clone()).style(Theme::title(theme.foreground).font_size(16.0));
        let text = Text::new(self.text.clone())
            .style(Theme::text(theme.muted_foreground))
            .align(TextAlign::Center);
        let words = Column::new([title, text])
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let mut rows: Vec<Widget> = vec![ExcludeSemantics::new(cards).into(), words.into()];
        if !self.actions.is_empty() {
            let actions = Wrap::new(self.actions.iter().cloned())
                .alignment(WrapAlignment::Center)
                .spacing(8.0)
                .run_spacing(8.0);
            rows.push(actions.into());
        }
        Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(18.0)
            .into()
    }
}

impl From<StackedEmpty> for Widget {
    fn from(value: StackedEmpty) -> Self {
        hovering(move |changes| {
            let own = value.clone();
            Builder::new(move |context| own.build(changes, &Theme::of(context))).into()
        })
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
