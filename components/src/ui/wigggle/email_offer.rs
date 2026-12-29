//! Something in return for an e-mail address.

use super::{
    super::{button::Button, input::Input, theme::Theme},
    tile::{Shape, line, tile},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct EmailOffer {
    title: String,
    text: String,
    action: String,
    on_claim: Rc<dyn Fn(String)>,
}

impl EmailOffer {
    /// `on_claim` gets what looks like an address.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        text: impl Into<String>,
        action: impl Into<String>,
        on_claim: impl Fn(String) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            text: text.into(),
            action: action.into(),
            on_claim: Rc::new(on_claim),
        }
    }

    fn claim(&self, local: &Local) {
        let address = local.address.text().trim().to_owned();
        let fits = looks_like_an_address(&address);
        local.wrong.set(!fits);
        if fits {
            (self.on_claim)(address);
        }
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let words = [
            line(&self.title, Theme::label(theme.card_foreground)),
            line(&self.text, Theme::small(theme.muted_foreground)),
        ];
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
        let (submit, press) = (self.clone(), self.clone());
        let (typed, sent) = (Rc::clone(local), Rc::clone(local));
        let field = Input::new("E-mail", local.address.clone())
            .placeholder("you@example.com")
            .invalid(local.wrong.get())
            .on_submit(move |_| submit.claim(&typed));
        let button = Button::new(self.action.clone()).on_press(move || press.claim(&sent));
        let content = Column::new([Widget::from(words), field.into(), button.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Square, content)
    }
}

/// Whether there is something on both sides of one `@`, and a dot after it.
/// Only a letter to it tells whether an address works.
#[must_use]
pub fn looks_like_an_address(text: &str) -> bool {
    let host = |host: &str| {
        let parts = host.rsplit_once('.');
        parts.is_some_and(|(name, end)| !name.is_empty() && !end.is_empty())
    };
    !text.contains(char::is_whitespace)
        && text
            .split_once('@')
            .is_some_and(|(name, rest)| !name.is_empty() && !rest.contains('@') && host(rest))
}

struct Local {
    address: TextEditingController,
    wrong: Signal<bool>,
}

impl From<EmailOffer> for Widget {
    fn from(value: EmailOffer) -> Self {
        let local = || {
            Rc::new(Local {
                address: TextEditingController::new(),
                wrong: Signal::new(false),
            })
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
    }
}

// Adapted from Wigggle UI, <https://github.com/wigggle-ui/ui>, under the MIT License:
//
// Copyright (c) 2025 wigggle-ui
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
