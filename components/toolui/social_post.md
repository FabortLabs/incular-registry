# Social post

A post as it looks in a feed, such as one that is about to be sent.

```sh
cargo incular add toolui/social_post
```

- Works with incular 0.1.6
- Also adds: avatar, pressable, theme, toolui/panel

## Usage

```rust
use crate::ui::{
    icons::lucide, toolui::social_post::{PostAction, SocialPost},
    vector::{Vector, vector},
};
use incular::prelude::*;

fn action(name: &str, count: u32, icon: Vector) -> PostAction {
    PostAction::new(name, count, move |color| vector(icon, 16.0, color))
}

pub fn preview() -> Widget {
    let like = action("Like", 1_283, lucide::HEART);
    SocialPost::new(
        "Ines Marsh",
        "@inesmarsh · 2 h",
        "The lighthouse is open to visitors again. Bring a coat, and someone to share the soup with.",
    )
    .action(action("Reply", 48, lucide::MESSAGE_CIRCLE))
    .action(action("Repost", 212, lucide::REPEAT_2))
    .action(like.toggle(Signal::new(true), Color::rgba(244, 63, 94, 255)))
    .action(action("Share", 0, lucide::SHARE_2))
    .into()
}
```

Its icons: `cargo incular add icons/lucide/heart icons/lucide/message-circle icons/lucide/repeat-2 icons/lucide/share-2`

## Examples

### With a picture

```rust
use crate::ui::{
    icons::lucide, toolui::social_post::{PostAction, SocialPost},
    vector::{Vector, vector},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

fn action(name: &str, count: u32, icon: Vector) -> PostAction {
    PostAction::new(name, count, move |color| vector(icon, 16.0, color))
}

pub fn picture() -> Widget {
    let dusk = LinearGradient::new(
        Offset::ZERO,
        Offset::new(0.0, 180.0),
        GradientStops::even(&[Color::rgba(30, 27, 75, 255), Color::rgba(251, 146, 60, 255)]),
    );
    let like = action("Like", 311, lucide::HEART);
    SocialPost::new(
        "Ruth Oduya",
        "Night train driver · 1 d",
        "The best window is mine.",
    )
    .media(Container::new().background(dusk), 180.0)
    .action(like.toggle(Signal::new(false), Color::rgba(244, 63, 94, 255)))
    .action(action("Comment", 27, lucide::MESSAGE_CIRCLE))
    .action(action("Send", 0, lucide::SEND))
    .into()
}
```

Its icons: `cargo incular add icons/lucide/heart icons/lucide/message-circle icons/lucide/send`

## ui/toolui/social_post.rs

```rust
//! A post as it looks in a feed, such as one that is about to be sent.

use super::{
    super::{avatar::Avatar, pressable::Pressable, theme::Theme},
    panel::{panel, stack},
};
use incular::prelude::*;
use std::rc::Rc;

type Face = Rc<dyn Fn(Color) -> Widget>;

/// Something to do with a post, and how often it was done.
#[derive(Clone)]
pub struct PostAction {
    name: String,
    count: u32,
    face: Face,
    on: Option<(Signal<bool>, Color)>,
    on_press: Option<Rc<dyn Fn()>>,
}

impl PostAction {
    /// `face` makes a 16 by 16 icon in a colour.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        count: u32,
        face: impl Fn(Color) -> Widget + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            count,
            face: Rc::new(face),
            on: None,
            on_press: None,
        }
    }

    /// Stays on until it is pressed again, in `color` and counted with the
    /// others, such as a like.
    #[must_use]
    pub fn toggle(mut self, on: Signal<bool>, color: Color) -> Self {
        self.on = Some((on, color));
        self
    }

    #[must_use]
    pub fn on_press(mut self, on_press: impl Fn() + 'static) -> Self {
        self.on_press = Some(Rc::new(on_press));
        self
    }

    fn build(&self) -> Widget {
        let own = self.clone();
        let on = self.on.as_ref().is_some_and(|(on, _)| on.get());
        let count = self.count.saturating_add(u32::from(on));
        let toggles = self.on.is_some();
        let press = self.clone();
        Pressable::new(self.name.clone(), move |theme, state| {
            let color = match &own.on {
                Some((_, color)) if on => *color,
                _ if state.hovered => theme.card_foreground,
                _ => theme.muted_foreground,
            };
            let mut parts = vec![(own.face)(color)];
            if count > 0 {
                let count = Text::new(short(count));
                parts.push(count.style(Theme::small(color)).into());
            }
            let row = Row::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0);
            Padding::new(EdgeInsets::symmetric(4.0, 6.0), row).into()
        })
        .semantics(move |semantics| {
            let semantics = semantics.value(count.to_string());
            if toggles {
                semantics.toggled(on)
            } else {
                semantics
            }
        })
        .on_press(move || {
            if let Some((on, _)) = &press.on {
                on.update(|on| *on = !*on);
            }
            if let Some(on_press) = &press.on_press {
                on_press();
            }
        })
        .into()
    }
}

/// A count in little room, such as `12.4k`.
fn short(count: u32) -> String {
    match count {
        0..1_000 => count.to_string(),
        1_000..100_000 => {
            let (whole, tenth) = (count / 1_000, count % 1_000 / 100);
            if tenth == 0 {
                format!("{whole}k")
            } else {
                format!("{whole}.{tenth}k")
            }
        }
        100_000..1_000_000 => format!("{}k", count / 1_000),
        _ => format!("{}M", count / 1_000_000),
    }
}

#[derive(Clone)]
pub struct SocialPost {
    author: String,
    about: String,
    text: String,
    media: Option<(Widget, f32)>,
    actions: Vec<PostAction>,
}

impl SocialPost {
    /// `about` is small beside the author, such as the handle and the time.
    #[must_use]
    pub fn new(
        author: impl Into<String>,
        about: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            author: author.into(),
            about: about.into(),
            text: text.into(),
            media: None,
            actions: Vec::new(),
        }
    }

    /// A picture below the text, and its height.
    #[must_use]
    pub fn media(mut self, media: impl Into<Widget>, height: f32) -> Self {
        self.media = Some((media.into(), height));
        self
    }

    #[must_use]
    pub fn action(mut self, action: PostAction) -> Self {
        self.actions.push(action);
        self
    }

    fn build(&self, theme: &Theme) -> Widget {
        let one = |text: &String, style: TextStyle| {
            Text::new(text.clone())
                .style(style)
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis)
        };
        let names = Column::new([
            one(&self.author, Theme::label(theme.card_foreground)),
            one(&self.about, Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let head = Row::new([
            Widget::from(Avatar::new(self.author.clone())),
            Expanded::new(names).into(),
        ])
        .spacing(12.0);
        let text = Text::new(self.text.clone()).style(Theme::text(theme.card_foreground));
        let mut parts = vec![head.into(), Widget::from(text)];
        parts.extend(self.media.clone().map(|(media, height)| {
            let media = SizedBox::new().height(height).child(media);
            let round = BorderRadius::circular(theme.radius * 1.5);
            ClipRRect::new(round, media).into()
        }));
        if !self.actions.is_empty() {
            let actions = self.actions.iter().map(PostAction::build);
            let actions = Row::new(actions).main_axis_alignment(MainAxisAlignment::SpaceBetween);
            parts.push(actions.into());
        }
        let label = format!("Post by {}", self.author);
        panel(theme, &label, stack(parts, 12.0))
    }
}

impl From<SocialPost> for Widget {
    fn from(value: SocialPost) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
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
