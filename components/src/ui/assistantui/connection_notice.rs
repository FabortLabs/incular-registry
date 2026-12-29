//! Says that the connection was lost, and when it is back.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    marks::{Mark, mark},
    spinner::Spinner,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Connection {
    /// Nothing is shown.
    Online,
    Lost,
    /// The number of this try.
    Trying(u32),
    /// It goes on, after this many tokens were caught up with.
    Back(u32),
}

#[derive(Clone)]
pub struct ConnectionNotice {
    connection: Signal<Connection>,
    on_retry: Rc<dyn Fn()>,
}

impl ConnectionNotice {
    #[must_use]
    pub fn new(connection: Signal<Connection>, on_retry: impl Fn() + 'static) -> Self {
        Self {
            connection,
            on_retry: Rc::new(on_retry),
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        let (sign, text) = match self.connection.get() {
            Connection::Online => return SizedBox::shrink().into(),
            Connection::Lost => (
                mark(Mark::Warning, 16.0, theme.destructive_text()),
                "Connection lost. The answer is still being written.".to_owned(),
            ),
            Connection::Trying(attempt) => (
                Spinner::new("Connecting").size(16.0).into(),
                format!("Connecting again, try {attempt}"),
            ),
            Connection::Back(tokens) => (
                icon(Glyph::Check, 16.0, theme.foreground),
                format!("Back again, {tokens} tokens later"),
            ),
        };
        let text = Text::new(text).style(Theme::text(theme.foreground));
        let retry = (self.connection.get() == Connection::Lost).then(|| {
            let on_retry = Rc::clone(&self.on_retry);
            Button::new("Try again")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || on_retry())
                .into()
        });
        let line = Row::new([sign, Expanded::new(text).into()].into_iter().chain(retry));
        let notice = Container::new()
            .padding(EdgeInsets::symmetric(14.0, 10.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(line.spacing(10.0));
        Semantics::new(notice)
            .role(SemanticRole::Status)
            .container(true)
            .explicit_child_nodes(true)
            .live_region(true)
            .into()
    }
}

impl From<ConnectionNotice> for Widget {
    fn from(value: ConnectionNotice) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from assistant-ui, <https://github.com/assistant-ui/assistant-ui>, under the MIT License:
//
// Copyright (c) 2026 AgentbaseAI Inc.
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
