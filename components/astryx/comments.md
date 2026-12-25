# Comments

What people say about something, and what happened to it, in order of time.

```sh
cargo incular add astryx/comments
```

- Works with incular 0.1.6
- Also adds: avatar, button, textarea, theme

## Usage

```rust
use crate::ui::astryx::comments::{Comment, CommentAction, Comments, Entry};
use incular::prelude::*;

pub fn preview() -> Widget {
    let thread = |first, replies, resolved| Entry::Thread {
        first,
        replies,
        resolved,
    };
    let entries = Signal::new(vec![
        thread(
            Comment::new(
                "Ada Holt",
                "Monday",
                "The door is too narrow for the piano.",
            ),
            vec![Comment::new("Tom Reed", "Monday", "Made it 10 cm wider.")],
            true,
        ),
        Entry::Event {
            text: "Tom Reed added a new plan".into(),
            time: "Tuesday".into(),
        },
        thread(
            Comment::new("Ines Marsh", "2 hours ago", "Can the roof be slate?"),
            vec![Comment::new(
                "Ada Holt",
                "1 hour ago",
                "It can, for a bit more.",
            )],
            false,
        ),
    ]);
    let own = entries.clone();
    let act = move |action| {
        own.update(|entries| match action {
            CommentAction::Add(text) => entries.push(Entry::Thread {
                first: Comment::new("You", "now", text),
                replies: Vec::new(),
                resolved: false,
            }),
            CommentAction::Reply { thread, text } => {
                if let Some(Entry::Thread { replies, .. }) = entries.get_mut(thread) {
                    replies.push(Comment::new("You", "now", text));
                }
            }
            CommentAction::Resolve { thread, resolved } => {
                if let Some(Entry::Thread { resolved: is, .. }) = entries.get_mut(thread) {
                    *is = resolved;
                }
            }
        });
    };
    SizedBox::new()
        .width(420.0)
        .child(Comments::new(entries, act))
        .into()
}
```

## ui/astryx/comments.rs

```rust
//! What people say about something, and what happened to it, in order of time.

use super::super::{
    avatar::Avatar,
    button::{Button, ButtonSize, ButtonVariant},
    textarea::Textarea,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Comment {
    pub author: String,
    /// Shown as you write it, such as `2 hours ago`.
    pub time: String,
    pub text: String,
}

impl Comment {
    #[must_use]
    pub fn new(
        author: impl Into<String>,
        time: impl Into<String>,
        text: impl Into<String>,
    ) -> Self {
        Self {
            author: author.into(),
            time: time.into(),
            text: text.into(),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Entry {
    /// Something that happened, such as `Ines moved this to Done`.
    Event { text: String, time: String },
    Thread {
        first: Comment,
        replies: Vec<Comment>,
        /// Shows only its first comment.
        resolved: bool,
    },
}

/// What people did. Change the entries when you hear of it. Threads are
/// counted from 0 among all entries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CommentAction {
    Add(String),
    Reply { thread: usize, text: String },
    Resolve { thread: usize, resolved: bool },
}

/// The entries are a signal you own, the oldest first. It is as wide as its
/// parent.
#[derive(Clone)]
pub struct Comments {
    entries: Signal<Vec<Entry>>,
    on_action: Rc<dyn Fn(CommentAction)>,
}

struct Local {
    draft: TextEditingController,
    reply: TextEditingController,
    /// The thread that is being replied to.
    open: Signal<Option<usize>>,
}

impl Comments {
    #[must_use]
    pub fn new(entries: Signal<Vec<Entry>>, on_action: impl Fn(CommentAction) + 'static) -> Self {
        Self {
            entries,
            on_action: Rc::new(on_action),
        }
    }

    fn thread(
        &self,
        local: &Local,
        theme: &Theme,
        (index, first, replies, resolved): (usize, &Comment, &[Comment], bool),
    ) -> Widget {
        let quiet = |label: &str| {
            Button::new(label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
        };
        let act = self.on_action.clone();
        let settle = quiet(if resolved { "Reopen" } else { "Resolve" }).on_press(move || {
            act(CommentAction::Resolve {
                thread: index,
                resolved: !resolved,
            });
        });
        let mut parts = vec![comment(theme, first, 28.0)];
        if resolved {
            let count = match replies.len() {
                0 => "Resolved".to_string(),
                1 => "Resolved, 1 reply".to_string(),
                count => format!("Resolved, {count} replies"),
            };
            let state = Text::new(count).style(Theme::small(theme.muted_foreground));
            let row = Row::new([Widget::from(Expanded::new(state)), settle.into()]);
            parts.push(Padding::new(EdgeInsets::only(38.0, 0.0, 0.0, 0.0), row).into());
        } else {
            let mut under: Vec<Widget> = replies
                .iter()
                .map(|reply| comment(theme, reply, 24.0))
                .collect();
            if local.open.get() == Some(index) {
                let act = self.on_action.clone();
                let open = local.open.clone();
                under.push(writing("Reply", &local.reply, move |text| {
                    open.set(None);
                    act(CommentAction::Reply {
                        thread: index,
                        text,
                    });
                }));
            } else {
                let (open, words) = (local.open.clone(), local.reply.clone());
                let reply = quiet("Reply").on_press(move || {
                    words.clear();
                    open.set(Some(index));
                });
                let row = Row::new([Widget::from(reply), settle.into()]).spacing(4.0);
                under.push(row.into());
            }
            let under = Column::new(under)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0);
            parts.push(Padding::new(EdgeInsets::only(38.0, 0.0, 0.0, 0.0), under).into());
        }
        let thread = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0);
        let thread = Semantics::new(thread)
            .role(SemanticRole::ListItem)
            .label(format!("Thread by {}", first.author))
            .container(true)
            .explicit_child_nodes(true);
        if resolved {
            Opacity::new(0.75, thread).into()
        } else {
            thread.into()
        }
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let entries = self.entries.get();
        let entries = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| match entry {
                Entry::Event { text, time } => event(theme, text, time),
                Entry::Thread {
                    first,
                    replies,
                    resolved,
                } => self.thread(local, theme, (index, first, replies, *resolved)),
            });
        let list = Column::new(entries)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(20.0);
        let list = Semantics::new(list)
            .role(SemanticRole::List)
            .label("Comments")
            .container(true)
            .explicit_child_nodes(true);
        let act = self.on_action.clone();
        let add = writing("Comment", &local.draft, move |text| {
            act(CommentAction::Add(text));
        });
        Column::new([Widget::from(list), add])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(20.0)
            .into()
    }
}

fn comment(theme: &Theme, comment: &Comment, face: f32) -> Widget {
    let head = Wrap::new([
        Text::new(comment.author.clone()).style(Theme::label(theme.foreground)),
        Text::new(comment.time.clone()).style(Theme::small(theme.muted_foreground)),
    ])
    .cross_axis_alignment(WrapCrossAlignment::Center)
    .spacing(8.0);
    let text = Text::new(comment.text.clone()).style(Theme::text(theme.foreground));
    let words = Column::new([Widget::from(head), text.into()])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
    Row::new([
        Widget::from(Avatar::new(comment.author.clone()).size(face)),
        Expanded::new(words).into(),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Start)
    .spacing(10.0)
    .into()
}

fn event(theme: &Theme, text: &str, time: &str) -> Widget {
    let dot = Container::new().width(8.0).height(8.0).decoration(
        BoxDecoration::new()
            .color(theme.border)
            .border_radius(BorderRadius::circular(4.0)),
    );
    let dot = SizedBox::new()
        .width(28.0)
        .child(Center::new(dot).height_factor(1.0));
    let text = Text::new(format!("{text} · {time}")).style(Theme::small(theme.muted_foreground));
    let row = Row::new([Widget::from(dot), Expanded::new(text).into()]).spacing(10.0);
    Semantics::new(row)
        .role(SemanticRole::ListItem)
        .container(true)
        .into()
}

/// A place to write, with a button that hands the text over.
fn writing(name: &str, words: &TextEditingController, done: impl Fn(String) + 'static) -> Widget {
    let own = words.clone();
    let send = Button::new(if name == "Reply" { "Send" } else { "Comment" })
        .size(ButtonSize::Small)
        .on_press(move || {
            let text = own.text().trim().to_string();
            if !text.is_empty() {
                own.clear();
                done(text);
            }
        });
    let hint = format!("Write a {}", name.to_lowercase());
    let label = format!("Your {}", name.to_lowercase());
    let field = Textarea::new(label, words.clone())
        .lines(2, 6)
        .input(|input| input.placeholder(hint));
    Column::new([Widget::from(field), send.into()])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::End)
        .spacing(8.0)
        .into()
}

impl From<Comments> for Widget {
    fn from(value: Comments) -> Self {
        Self::with_mounted_value(
            || Local {
                draft: TextEditingController::new(),
                reply: TextEditingController::new(),
                open: Signal::new(None),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}

// Adapted from Astryx, <https://github.com/meta/astryx>, under the MIT License:
//
// Copyright (c) 2026 Meta Platforms, Inc.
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
