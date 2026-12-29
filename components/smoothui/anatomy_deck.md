# Anatomy deck

The layers of something, which come apart so that each can be seen.

```sh
cargo incular add smoothui/anatomy_deck
```

- Works with incular 0.1.6
- Also adds: letters, motion, pressable, theme

## Usage

```rust
use crate::ui::{button::Button, smoothui::anatomy_deck::AnatomyDeck, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(true),
        |open, context| {
            let theme = Theme::of(context);
            let sheet = |color: Color| {
                Container::new().decoration(
                    BoxDecoration::new()
                        .color(color)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(12.0)),
                )
            };
            let words = Column::new([
                Text::new("Upgrade").style(Theme::title(theme.foreground)),
                Text::new("Keep every version").style(Theme::small(theme.muted_foreground)),
            ])
            .main_axis_alignment(MainAxisAlignment::Center);
            let button = Align::new(Alignment::new(0.0, 0.7), Button::new("Continue"));
            let words = Align::new(Alignment::new(0.0, -0.6), words);
            AnatomyDeck::new(
                "A card, in layers",
                Size::new(180.0, 160.0),
                [
                    ("Shadow", Widget::from(sheet(Color::rgba(99, 102, 241, 70)))),
                    ("Surface", sheet(theme.card).into()),
                    ("Button", button.into()),
                    ("Words", words.into()),
                ],
                open.clone(),
            )
            .into()
        },
    )
}
```

## ui/smoothui/anatomy_deck.rs

```rust
//! The layers of something, which come apart so that each can be seen.

use super::super::{letters::position, motion::glide, pressable::Pressable, theme::Theme};
use incular::{config::Clip, core::Matrix4, prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// Press it to take it apart, and to put it together.
#[derive(Clone)]
pub struct AnatomyDeck {
    label: String,
    layers: Rc<[(String, Widget)]>,
    size: Size,
    open: Signal<bool>,
}

/// The room for the names beside the layers.
const NAMES: f32 = 130.0;
const APART: f32 = 46.0;

impl AnatomyDeck {
    /// The first layer is the lowest one. They all have the same `size`.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        size: Size,
        layers: impl IntoIterator<Item = (impl Into<String>, impl Into<Widget>)>,
        open: Signal<bool>,
    ) -> Self {
        let layers = layers.into_iter();
        Self {
            label: label.into(),
            layers: layers
                .map(|(name, layer)| (name.into(), layer.into()))
                .collect(),
            size,
            open,
        }
    }

    /// How far the layers go up from the lowest one, in all.
    fn rise(&self) -> f32 {
        APART * position(self.layers.len().saturating_sub(1))
    }

    fn deck(&self, open: f32, theme: &Theme) -> Widget {
        let rise = self.rise();
        // Flat on a table, seen from above one of its corners.
        let lying = Matrix4::rotation_x((open * 0.95).into())
            .multiply(Matrix4::rotation_z((open * -0.62).into()));
        // Where the left corner of a layer is that lies.
        let corner = self.size.width.mul_add(0.407, self.size.height * 0.29);
        let edge = self.size.width.mul_add(0.5, NAMES) - corner - 4.0;
        let layers = self
            .layers
            .iter()
            .enumerate()
            .flat_map(|(index, (name, layer))| {
                let up = position(index).mul_add(-APART, rise / 2.0) * open;
                let layer = SizedBox::new()
                    .width(self.size.width)
                    .height(self.size.height)
                    .child(layer.clone());
                let layer = Transform::from_matrix4(lying, layer.clone())
                    .map(|layer| layer.alignment(Alignment::CENTER))
                    .map_or_else(|| Widget::from(layer), Widget::from);
                let layer = Positioned::new(layer)
                    .left(NAMES)
                    .top(rise.mul_add(0.5, up));
                let name = Text::new(name.clone())
                    .style(Theme::small(theme.muted_foreground))
                    .align(TextAlign::End)
                    .max_lines(Some(1));
                let line = Container::new().height(1.0).color(theme.input);
                let words = [
                    Widget::from(Expanded::new(name)),
                    SizedBox::new().width(24.0).child(line).into(),
                ];
                let words = Row::new(words).spacing(6.0);
                let words = SizedBox::new().height(18.0).width(edge).child(words);
                let words = Opacity::new(((open - 0.5) * 2.0).max(0.0), words);
                // Behind its own layer, and in front of the one below.
                let middle = self.size.height.mul_add(0.5, rise.mul_add(0.5, up)) - 9.0;
                let words = Positioned::new(words).left(0.0).top(middle);
                [Widget::from(words), layer.into()]
            });
        let layers = Stack::new(layers).clip_behavior(Clip::None);
        SizedBox::new()
            .width(NAMES.mul_add(2.0, self.size.width))
            .height(self.size.height + rise)
            .child(layers)
            .into()
    }
}

impl From<AnatomyDeck> for Widget {
    fn from(value: AnatomyDeck) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let (own, open) = (value.clone(), value.open.get());
            let goal = if open { 1.0 } else { 0.0 };
            let deck = glide(goal, goal, Duration::from_millis(700), move |open| {
                own.deck(open, &theme)
            });
            let deck = Self::from(ExcludeSemantics::new(deck));
            let names = value.layers.iter().map(|(name, _)| name.as_str());
            let names = names.collect::<Vec<_>>().join(", ");
            let toggle = value.open.clone();
            Pressable::new(value.label.clone(), move |_, _| deck.clone())
                .radius(16.0)
                .semantics(move |semantics| {
                    semantics
                        .expanded(open)
                        .description(format!("Layers: {names}"))
                })
                .on_press(move || {
                    toggle.update(|open| *open = !*open);
                })
                .into()
        })
        .into()
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
