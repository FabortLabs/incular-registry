# Friend list

Friends, and whether they can play.

```sh
cargo incular add eightbit/friend_list
```

- Works with incular 0.1.6
- Also adds: eightbit/button, eightbit/pixel, theme

## Usage

```rust
use crate::ui::eightbit::friend_list::{Friend, FriendList, Presence};
use incular::prelude::*;

pub fn preview() -> Widget {
    FriendList::new(
        "Friends",
        [
            Friend::new("pixelpaula", "In the lobby", Presence::Online),
            Friend::new("grog", "Castle, floor 3", Presence::Playing),
            Friend::new("moth_lamp", "In the lobby", Presence::Online),
            Friend::new("oldtimer", "Seen 4 days ago", Presence::Offline),
        ],
        |_| {},
    )
    .into()
}
```

## ui/eightbit/friend_list.rs

```rust
//! Friends, and whether they can play.

use super::{
    super::theme::{Theme, hex},
    button::{Button, ButtonVariant},
    pixel::{frame, words},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Presence {
    Online,
    Playing,
    Offline,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Friend {
    pub name: String,
    /// What they do, or when they were there last.
    pub about: String,
    pub presence: Presence,
}

impl Friend {
    #[must_use]
    pub fn new(name: impl Into<String>, about: impl Into<String>, presence: Presence) -> Self {
        Self {
            name: name.into(),
            about: about.into(),
            presence,
        }
    }
}

/// `on_invite` is told which friend to ask. Only those who are online can be.
#[derive(Clone)]
pub struct FriendList {
    title: String,
    friends: Vec<Friend>,
    on_invite: Rc<dyn Fn(usize)>,
}

impl FriendList {
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        friends: impl IntoIterator<Item = Friend>,
        on_invite: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            friends: friends.into_iter().collect(),
            on_invite: Rc::new(on_invite),
        }
    }

    fn row(&self, index: usize, theme: &Theme) -> Widget {
        let friend = &self.friends[index];
        let (color, said) = match friend.presence {
            Presence::Online => (hex(0x0022_c55e), "online"),
            Presence::Playing => (hex(0x00fa_cc15), "playing"),
            Presence::Offline => (theme.muted_foreground, "offline"),
        };
        let dot = Container::new().width(8.0).height(8.0).color(color);
        let away = friend.presence == Presence::Offline;
        let name = if away {
            theme.muted_foreground
        } else {
            theme.card_foreground
        };
        let names = Column::new([
            words(friend.name.clone(), name, 13.0).max_lines(Some(1)),
            words(friend.about.clone(), theme.muted_foreground, 11.0).max_lines(Some(1)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let names = Semantics::new(names)
            .label(format!("{}, {said}, {}", friend.name, friend.about))
            .exclude_semantics(true);
        let mut row = vec![dot.into(), Widget::from(Expanded::new(names))];
        if friend.presence == Presence::Online {
            let invite = self.on_invite.clone();
            let button = Button::new("Invite")
                .variant(ButtonVariant::Outline)
                .on_press(move || invite(index));
            row.push(button.into());
        }
        let row = Row::new(row).spacing(12.0);
        SizedBox::new().height(48.0).child(row).into()
    }
}

impl From<FriendList> for Widget {
    fn from(value: FriendList) -> Self {
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let here = |friend: &&Friend| friend.presence != Presence::Offline;
            let there = value.friends.iter().filter(here).count();
            let head = Row::new([
                Self::from(Expanded::new(words(
                    value.title.clone(),
                    theme.card_foreground,
                    16.0,
                ))),
                words(
                    format!("{there}/{}", value.friends.len()),
                    theme.muted_foreground,
                    13.0,
                )
                .into(),
            ]);
            let rows = (0..value.friends.len()).map(|index| value.row(index, &theme));
            let all = Column::new(std::iter::once(head.into()).chain(rows))
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(6.0);
            frame(
                Padding::new(EdgeInsets::all(16.0), all),
                theme.card,
                theme.foreground,
            )
        })
        .into()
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
