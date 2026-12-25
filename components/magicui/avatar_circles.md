# Avatar circles

Overlapping portraits, with a count of the people not shown.

```sh
cargo incular add magicui/avatar_circles
```

- Works with incular 0.1.6
- Also adds: theme

## Usage

```rust
use crate::ui::magicui::avatar_circles::AvatarCircles;
use incular::prelude::*;

pub fn preview() -> Widget {
    AvatarCircles::new()
        .person("Ada Lovelace")
        .person("Grace Hopper")
        .person("Alan Turing")
        .person("Edsger Dijkstra")
        .more(99)
        .into()
}
```

## ui/magicui/avatar_circles.rs

```rust
//! Overlapping portraits, with a count of the people not shown.

use super::super::theme::Theme;
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone, Default)]
pub struct AvatarCircles {
    people: Vec<(String, Option<Widget>)>,
    more: u32,
}

impl AvatarCircles {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds someone, shown by their initials.
    #[must_use]
    pub fn person(mut self, name: impl Into<String>) -> Self {
        self.people.push((name.into(), None));
        self
    }

    /// Adds someone with a picture, which is clipped to a circle.
    #[must_use]
    pub fn portrait(mut self, name: impl Into<String>, picture: impl Into<Widget>) -> Self {
        self.people.push((name.into(), Some(picture.into())));
        self
    }

    /// Ends the row with `+99` when `more` is 99.
    #[must_use]
    pub fn more(mut self, more: u32) -> Self {
        self.more = more;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const SIZE: f32 = 40.0;
        const STEP: f32 = 28.0;
        let circle = |fill: Color, content: Widget| -> Widget {
            Container::new()
                .width(SIZE)
                .height(SIZE)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(2.0, theme.background))
                        .border_radius(BorderRadius::circular(SIZE / 2.0)),
                )
                .child(content)
                .into()
        };
        let text = |text: String, color: Color| -> Widget {
            Text::new(text)
                .style(Theme::small(color).font_weight(FontWeight::MEDIUM))
                .max_lines(Some(1))
                .into()
        };
        let mut circles: Vec<Widget> = self
            .people
            .iter()
            .map(|(name, picture)| {
                let content = picture.as_ref().map_or_else(
                    || text(initials(name), theme.secondary_foreground),
                    |picture| {
                        let clip =
                            ClipRRect::new(BorderRadius::circular(SIZE / 2.0), picture.clone());
                        Padding::new(EdgeInsets::all(2.0), clip).into()
                    },
                );
                circle(theme.secondary, content)
            })
            .collect();
        let mut names: Vec<String> = self.people.iter().map(|(name, _)| name.clone()).collect();
        if self.more > 0 {
            let count = text(format!("+{}", self.more), theme.primary_foreground);
            circles.push(circle(theme.primary, count));
            names.push(format!("{} more", self.more));
        }
        let mut width = 0.0;
        let mut placed = Vec::with_capacity(circles.len());
        for (index, circle) in circles.into_iter().enumerate() {
            if index > 0 {
                width += STEP;
            }
            placed.push(Positioned::new(circle).left(width).top(0.0));
        }
        let row = SizedBox::new()
            .width(width + SIZE)
            .height(SIZE)
            .child(Stack::new(placed));
        Semantics::new(ExcludeSemantics::new(row))
            .role(SemanticRole::Image)
            .label(names.join(", "))
            .into()
    }
}

/// The first letters of the first and last name.
fn initials(name: &str) -> String {
    let mut words = name.split_whitespace();
    let first = words.next();
    [first, words.next_back()]
        .into_iter()
        .flatten()
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

impl From<AvatarCircles> for Widget {
    fn from(value: AvatarCircles) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Magic UI, <https://github.com/magicuidesign/magicui>, under the MIT License:
//
// Copyright (c) Magic UI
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
