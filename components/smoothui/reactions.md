# Reactions

Emoji with counts under a message, with a small burst when you add yours.

```sh
cargo incular add smoothui/reactions
```

- Works with incular 0.1.6
- Also adds: drawing, motion, pressable, theme

## Usage

```rust
use crate::ui::smoothui::reactions::{Reaction, Reactions};
use incular::prelude::*;

pub fn preview() -> Widget {
    Reactions::new([
        Reaction::new("👍", "Thumbs up", 12, Signal::new(true)),
        Reaction::new("🎉", "Party", 4, Signal::new(false)),
        Reaction::new("👀", "Eyes", 1, Signal::new(false)),
    ])
    .into()
}
```

## ui/smoothui/reactions.rs

```rust
//! Emoji with counts under a message, with a small burst when you add yours.

use super::super::{
    drawing::{center, fade, over, scatter, square, stroke},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{config::Clip, prelude::*};
use std::{f32::consts::TAU, rc::Rc, time::Duration};

/// Whether the user reacted is a signal you own.
#[derive(Clone)]
pub struct Reaction {
    symbol: String,
    name: String,
    others: u32,
    reacted: Signal<bool>,
}

impl Reaction {
    /// `name` is what the emoji `symbol` means. `others` counts the reactions
    /// of others; the user's is added to them.
    #[must_use]
    pub fn new(
        symbol: impl Into<String>,
        name: impl Into<String>,
        others: u32,
        reacted: Signal<bool>,
    ) -> Self {
        Self {
            symbol: symbol.into(),
            name: name.into(),
            others,
            reacted,
        }
    }

    fn build(&self, bursts: &Signal<u32>) -> Widget {
        let on = self.reacted.get();
        let count = self.others.saturating_add(u32::from(on));
        let symbol = self.symbol.clone();
        let (reacted, burst) = (self.reacted.clone(), bursts.clone());
        let button = Pressable::new(format!("{}, {count}", self.name), move |theme, state| {
            let (fill, line) = match (on, state.hovered) {
                (true, _) => (theme.accent, theme.foreground),
                (false, true) => (theme.accent, theme.input),
                (false, false) => (theme.background, theme.border),
            };
            let text = [
                Text::new(symbol.clone()).style(Theme::text(theme.foreground).font_size(16.0)),
                Text::new(count.to_string()).style(Theme::label(theme.foreground)),
            ];
            Container::new()
                .height(34.0)
                .padding(EdgeInsets::symmetric(12.0, 0.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, line))
                        .border_radius(BorderRadius::circular(17.0)),
                )
                .child(
                    Row::new(text)
                        .main_axis_size(MainAxisSize::Min)
                        .spacing(6.0),
                )
                .into()
        })
        .radius(17.0)
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(move || {
            if !on {
                burst.set(burst.get_untracked().wrapping_add(1));
            }
            reacted.set(!on);
        });
        let times = bursts.get();
        Builder::new(move |context| {
            let color = Theme::of(context).primary;
            let sparks: Widget = if times == 0 {
                SizedBox::shrink().into()
            } else {
                // A new key starts the animation again.
                let burst = glide(0.0, 1.0, Duration::from_millis(550), move |grown| {
                    over(SizedBox::expand(), (grown, color), draw)
                });
                KeyedSubtree::new(ValueKey::new(times), burst).into()
            };
            Stack::new([
                Widget::from(button.clone()),
                Positioned::fill(IgnorePointer::new(sparks)).into(),
            ])
            .clip_behavior(Clip::None)
            .into()
        })
        .into()
    }
}

/// A ring and dots that fly outwards and fade.
#[allow(
    clippy::trivially_copy_pass_by_ref,
    reason = "every drawing takes this"
)]
fn draw(&(grown, color): &(f32, Color), canvas: &mut Canvas, size: Size) {
    const DOTS: u16 = 10;
    if grown >= 1.0 {
        return;
    }
    let middle = center(size);
    let ring = stroke(fade(color, (1.0 - grown) * 0.6), 1.5);
    canvas.draw_oval(square(middle, grown.mul_add(18.0, 6.0)), &ring);
    for dot in 0..DOTS {
        let angle = scatter(dot).mul_add(0.4, f32::from(dot)) / f32::from(DOTS) * TAU;
        let distance = scatter(dot + DOTS).mul_add(18.0, 24.0) * grown;
        let (sin, cos) = angle.sin_cos();
        let at = Offset::new(
            cos.mul_add(distance, middle.x),
            sin.mul_add(distance, middle.y),
        );
        let paint = Paint::new().color(fade(color, 1.0 - grown));
        canvas.draw_oval(square(at, 2.0), &paint);
    }
}

#[derive(Clone)]
pub struct Reactions {
    reactions: Rc<[Reaction]>,
}

impl Reactions {
    #[must_use]
    pub fn new(reactions: impl IntoIterator<Item = Reaction>) -> Self {
        Self {
            reactions: reactions.into_iter().collect(),
        }
    }
}

impl From<Reactions> for Widget {
    fn from(value: Reactions) -> Self {
        let buttons = value.reactions.iter().cloned().map(|reaction| {
            Self::with_mounted_value(|| Signal::new(0), move |bursts, _| reaction.build(bursts))
        });
        let buttons = Wrap::new(buttons).spacing(8.0).run_spacing(8.0);
        Semantics::new(buttons)
            .role(SemanticRole::Group)
            .label("Reactions")
            .container(true)
            .explicit_child_nodes(true)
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
