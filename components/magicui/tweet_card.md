# Tweet card

A post from a social network, to show on a page.

```sh
cargo incular add magicui/tweet_card
```

- Works with incular 0.1.6
- Also adds: avatar, figures, icon, theme

## Usage

```rust
use crate::ui::magicui::tweet_card::TweetCard;
use incular::prelude::*;

pub fn preview() -> Widget {
    let post = TweetCard::new(
        "Ada Lovelace",
        "ada",
        "The engine weaves patterns of numbers just as the loom weaves flowers and leaves.",
        "12 June 2026",
    )
    .verified(true)
    .likes(1843);
    SizedBox::new().width(360.0).child(post).into()
}
```

## Examples

### With a picture

```rust
use crate::ui::{magicui::tweet_card::TweetCard, theme::hex};
use incular::prelude::*;

pub fn picture() -> Widget {
    let picture = Container::new().height(160.0).color(hex(0xf5_9e_0b));
    let post = TweetCard::new(
        "Grace Hopper",
        "grace",
        "Found the bug.",
        "9 September 2026",
    )
    .picture(picture);
    SizedBox::new().width(360.0).child(post).into()
}
```

## ui/magicui/tweet_card.rs

```rust
//! A post from a social network, to show on a page.

use super::super::{
    avatar::Avatar,
    figures::grouped,
    icon::{Glyph, icon},
    theme::{Theme, hex},
};
use incular::prelude::*;

#[derive(Clone)]
pub struct TweetCard {
    name: String,
    handle: String,
    text: String,
    date: String,
    verified: bool,
    likes: Option<u32>,
    picture: Option<Widget>,
}

impl TweetCard {
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        handle: impl Into<String>,
        text: impl Into<String>,
        date: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            handle: handle.into(),
            text: text.into(),
            date: date.into(),
            verified: false,
            likes: None,
            picture: None,
        }
    }

    /// Whether there is a tick next to the name.
    #[must_use]
    pub fn verified(mut self, verified: bool) -> Self {
        self.verified = verified;
        self
    }

    #[must_use]
    pub fn likes(mut self, likes: u32) -> Self {
        self.likes = Some(likes);
        self
    }

    /// Something to show below the text.
    #[must_use]
    pub fn picture(mut self, picture: impl Into<Widget>) -> Self {
        self.picture = Some(picture.into());
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let quiet = |text: String| -> Widget {
            Text::new(text)
                .style(Theme::small(theme.muted_foreground))
                .into()
        };
        let tick: Option<Widget> = self.verified.then(|| {
            let tick = Container::new()
                .width(16.0)
                .height(16.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(hex(0x1d_9b_f0))
                        .border_radius(BorderRadius::circular(8.0)),
                )
                .child(icon(Glyph::Check, 10.0, Color::WHITE));
            Semantics::new(tick).label("Verified").into()
        });
        let name = Text::new(self.name.clone())
            .style(Theme::label(theme.card_foreground))
            .into();
        let name = Row::new(std::iter::once(name).chain(tick))
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let who = Column::new([name.into(), quiet(format!("@{}", self.handle))])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        let head = Row::new([
            Widget::from(Avatar::new(self.name.clone()).size(40.0)),
            Expanded::new(who).into(),
        ])
        .spacing(12.0);
        let text = Text::new(self.text.clone()).style(Theme::text(theme.card_foreground));
        let picture: Option<Widget> = self.picture.clone().map(|picture| {
            ClipRRect::new(BorderRadius::circular(theme.radius + 2.0), picture).into()
        });
        let likes: Option<Widget> = self.likes.map(|likes| {
            let heart = Text::new("\u{2665}").style(Theme::small(hex(0xf9_18_80)));
            let count = quiet(grouped(f64::from(likes), 0));
            let likes = Row::new([heart.into(), count])
                .main_axis_size(MainAxisSize::Min)
                .spacing(4.0);
            Semantics::new(likes).label("Likes").into()
        });
        let foot = Row::new(likes.into_iter().chain([quiet(self.date.clone())])).spacing(16.0);
        let parts = [head.into(), text.into()]
            .into_iter()
            .chain(picture)
            .chain([foot.into()]);
        Container::new()
            .padding(EdgeInsets::all(16.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(
                Column::new(parts.collect::<Vec<Widget>>())
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(12.0),
            )
            .into()
    }
}

impl From<TweetCard> for Widget {
    fn from(value: TweetCard) -> Self {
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
