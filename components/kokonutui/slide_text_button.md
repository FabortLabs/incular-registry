# Slide text button

A button whose text rolls up to another under the pointer.

```sh
cargo incular add kokonutui/slide_text_button
```

- Works with incular 0.1.6
- Also adds: motion, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::slide_text_button::SlideTextButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    SlideTextButton::new("Browse components", "There are hundreds", || {}).into()
}
```

## Examples

### Outlined

```rust
use crate::ui::kokonutui::slide_text_button::SlideTextButton;
use incular::prelude::*;

pub fn outlined() -> Widget {
    SlideTextButton::new("Read the docs", "Read the docs", || {})
        .outlined()
        .into()
}
```

## ui/kokonutui/slide_text_button.rs

```rust
//! A button whose text rolls up to another under the pointer.

use super::super::{motion::glide, pressable::Pressable, theme::Theme};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct SlideTextButton {
    text: String,
    under: String,
    outlined: bool,
    on_press: Rc<dyn Fn()>,
}

impl SlideTextButton {
    /// `under` is shown while the pointer is on it.
    #[must_use]
    pub fn new(
        text: impl Into<String>,
        under: impl Into<String>,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            text: text.into(),
            under: under.into(),
            outlined: false,
            on_press: Rc::new(on_press),
        }
    }

    /// With a line around it instead of a fill.
    #[must_use]
    pub const fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }
}

impl From<SlideTextButton> for Widget {
    fn from(value: SlideTextButton) -> Self {
        const HEIGHT: f32 = 40.0;
        let on_press = value.on_press.clone();
        Pressable::new(value.text.clone(), move |theme, state| {
            let (fill, color) = match (value.outlined, state.hovered) {
                (false, _) => (theme.primary, theme.primary_foreground),
                (true, false) => (theme.background, theme.foreground),
                (true, true) => (theme.accent, theme.foreground),
            };
            let texts = [value.text.clone(), value.under.clone()];
            let place = if state.hovered { 1.0 } else { 0.0 };
            let sliding = glide(place, place, Duration::from_millis(220), move |place| {
                let texts = texts.iter().zip([0.0_f32, 1.0]).map(|(text, own)| {
                    let away = own - place;
                    let text = Text::new(text.clone())
                        .style(Theme::label(color))
                        .max_lines(Some(1));
                    let text = Opacity::new(1.0 - away.abs().min(1.0), text);
                    // Both take their room, so that the wider one counts.
                    FractionalTranslation::new(Offset::new(0.0, away), text)
                });
                Stack::new(texts).alignment(Alignment::CENTER).into()
            });
            let line = if value.outlined {
                theme.input
            } else {
                Color::TRANSPARENT
            };
            let sliding = Row::new([sliding]).main_axis_size(MainAxisSize::Min);
            Container::new()
                .height(HEIGHT)
                .padding(EdgeInsets::symmetric(28.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, line))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(ClipRect::new(sliding))
                .into()
        })
        .on_press(move || on_press())
        .into()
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
