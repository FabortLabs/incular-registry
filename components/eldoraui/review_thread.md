# Review thread

Comments on a line of code, with a reply and a way to settle them.

```sh
cargo incular add eldoraui/review_thread
```

- Works with incular 0.1.6
- Also adds: badge, button, textarea, theme

## Usage

```rust
use crate::ui::eldoraui::review_thread::{Comment, ReviewThread};
use incular::prelude::*;

pub fn preview() -> Widget {
    let comments = Signal::new(vec![
        Comment::new("Ada", "2 hours ago", "What happens for an empty list?"),
        Comment::new("Grace", "1 hour ago", "It returns early, see line 12."),
    ]);
    let replies = comments.clone();
    ReviewThread::new(
        "let first = items.first()?;",
        comments,
        Signal::new(false),
        move |text| {
            replies.update(|comments| comments.push(Comment::new("You", "now", text)));
        },
    )
    .into()
}
```

## ui/eldoraui/review_thread.rs

```rust
//! Comments on a line of code, with a reply and a way to settle them.

use super::super::{
    badge::Badge,
    button::{Button, ButtonSize, ButtonVariant},
    textarea::Textarea,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Comment {
    author: String,
    time: String,
    text: String,
}

impl Comment {
    /// `time` is shown as you write it, such as "2 hours ago".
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

    fn build(&self, theme: &Theme) -> Widget {
        let head = Wrap::new([
            Text::new(self.author.clone()).style(Theme::label(theme.card_foreground)),
            Text::new(self.time.clone()).style(Theme::small(theme.muted_foreground)),
        ])
        .spacing(8.0);
        let comment = Column::new([
            Widget::from(head),
            Text::new(self.text.clone())
                .style(Theme::text(theme.card_foreground))
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(2.0);
        Semantics::new(comment)
            .role(SemanticRole::ListItem)
            .container(true)
            .into()
    }
}

/// The comments and whether they are settled are signals you own.
#[derive(Clone)]
pub struct ReviewThread {
    line: String,
    comments: Signal<Vec<Comment>>,
    resolved: Signal<bool>,
    on_reply: Rc<dyn Fn(String)>,
}

impl ReviewThread {
    /// `line` is the code it is about. `on_reply` gets the text of a reply;
    /// add it to `comments` there.
    #[must_use]
    pub fn new(
        line: impl Into<String>,
        comments: Signal<Vec<Comment>>,
        resolved: Signal<bool>,
        on_reply: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            line: line.into(),
            comments,
            resolved,
            on_reply: Rc::new(on_reply),
        }
    }

    fn build(&self, draft: &TextEditingController, theme: &Theme) -> Widget {
        let resolved = self.resolved.get();
        let code = Container::new()
            .padding(EdgeInsets::symmetric(12.0, 8.0))
            .color(theme.muted)
            .child(
                Text::new(self.line.clone())
                    .style(Theme::mono(Theme::text(theme.foreground).font_size(13.0)))
                    .max_lines(Some(1))
                    .overflow(TextOverflow::Ellipsis),
            );
        let state = if resolved { "Resolved" } else { "Open" };
        let toggle = self.resolved.clone();
        let settle = if resolved { "Reopen" } else { "Resolve" };
        let settle = Button::new(settle)
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || {
                toggle.set(!resolved);
            });
        let head = Row::new([
            Semantics::new(Badge::new(state)).live_region(true).into(),
            Expanded::new(SizedBox::shrink()).into(),
            Widget::from(settle),
        ]);
        let mut parts = vec![Widget::from(head)];
        let comments = self.comments.get();
        if !resolved {
            let list = Column::new(comments.iter().map(|comment| comment.build(theme)))
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0);
            parts.push(
                Semantics::new(list)
                    .role(SemanticRole::List)
                    .label("Comments")
                    .container(true)
                    .explicit_child_nodes(true)
                    .into(),
            );
            parts.push(
                Textarea::new("Reply", draft.clone())
                    .input(|input| input.placeholder("Reply"))
                    .into(),
            );
            let (text, on_reply) = (draft.clone(), self.on_reply.clone());
            let send = Button::new("Send reply")
                .size(ButtonSize::Small)
                .on_press(move || {
                    let reply = text.text().trim().to_owned();
                    if !reply.is_empty() {
                        text.clear();
                        on_reply(reply);
                    }
                });
            parts.push(
                Align::new(Alignment::CENTER_RIGHT, send)
                    .height_factor(1.0)
                    .into(),
            );
        }
        let thread = Padding::new(
            EdgeInsets::all(12.0),
            Column::new(parts)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(12.0),
        );
        Container::new()
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(ClipRRect::new(
                theme.radius,
                ColoredBox::new(
                    theme.card,
                    Column::new([Widget::from(code), thread.into()])
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Stretch),
                ),
            ))
            .into()
    }
}

impl From<ReviewThread> for Widget {
    fn from(value: ReviewThread) -> Self {
        Self::with_mounted_value(TextEditingController::new, move |draft, context| {
            value.build(draft, &Theme::of(context))
        })
    }
}

// Adapted from Eldora UI, <https://github.com/karthikmudunuri/eldoraui>, under the MIT License:
//
// Copyright (c) Mudunuri Bhaskara Karthikeya Varma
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
