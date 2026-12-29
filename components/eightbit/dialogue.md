# Dialogue

What a character says, next to their portrait.

```sh
cargo incular add eightbit/dialogue
```

- Works with incular 0.1.6
- Also adds: eightbit/pixel, theme

## Usage

```rust
use crate::ui::eightbit::dialogue::Dialogue;
use incular::prelude::*;

pub fn preview() -> Widget {
    Dialogue::new("Old Hermit", "It's dangerous to go alone! Take this.").into()
}
```

## Examples

### The player

On the other side.

```rust
use crate::ui::eightbit::dialogue::Dialogue;
use incular::prelude::*;

pub fn player() -> Widget {
    Dialogue::new("You", "Thanks. What is it?")
        .player(true)
        .into()
}
```

## ui/eightbit/dialogue.rs

```rust
//! What a character says, next to their portrait.

use super::{
    super::theme::Theme,
    pixel::{frame, lettering},
};
use incular::{prelude::*, widgets::ExcludeSemantics};

#[derive(Clone)]
pub struct Dialogue {
    speaker: String,
    text: String,
    portrait: Option<Widget>,
    player: bool,
}

impl Dialogue {
    /// Without a portrait, the speaker's initial is shown.
    #[must_use]
    pub fn new(speaker: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            speaker: speaker.into(),
            text: text.into(),
            portrait: None,
            player: false,
        }
    }

    /// A 56 by 56 picture of the speaker.
    #[must_use]
    pub fn portrait(mut self, portrait: impl Into<Widget>) -> Self {
        self.portrait = Some(portrait.into());
        self
    }

    /// Whether this is the player, whose portrait is on the right.
    #[must_use]
    pub fn player(mut self, player: bool) -> Self {
        self.player = player;
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        const SIZE: f32 = 56.0;
        let portrait = self.portrait.clone().unwrap_or_else(|| {
            let initial: String = self.speaker.chars().take(1).collect();
            Center::new(Text::new(initial).style(lettering(theme.secondary_foreground, 24.0)))
                .into()
        });
        let portrait = frame(
            SizedBox::new().width(SIZE).height(SIZE).child(portrait),
            theme.secondary,
            theme.foreground,
        );
        let speech = Column::new([
            Text::new(self.speaker.clone()).style(lettering(theme.card_foreground, 13.0)),
            Text::new(self.text.clone()).style(
                lettering(theme.muted_foreground, 12.0)
                    .font_weight(FontWeight::NORMAL)
                    .line_height_absolute(20.0),
            ),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(6.0);
        let mut parts: [Widget; 2] = [
            ExcludeSemantics::new(portrait).into(),
            Expanded::new(frame(
                Container::new()
                    .padding(EdgeInsets::all(12.0))
                    // As wide as there is room, and as high as the text.
                    .child(Align::new(Alignment::TOP_LEFT, speech).height_factor(1.0)),
                theme.card,
                theme.foreground,
            ))
            .into(),
        ];
        if self.player {
            parts.reverse();
        }
        Row::new(parts).spacing(12.0).into()
    }
}

impl From<Dialogue> for Widget {
    fn from(value: Dialogue) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from 8bitcn, <https://github.com/TheOrcDev/8bitcn-ui>, under the MIT License:
//
// Copyright (c) 2025 8bitcn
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
