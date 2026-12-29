//! Asks whether something may be done from now on, and by how much.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    theme::Theme,
    toolui::panel::{heading, panel, stack},
};
use incular::prelude::*;
use std::rc::Rc;

/// The answer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Grant {
    Denied,
    Session,
    Always,
}

impl Grant {
    const fn receipt(self) -> &'static str {
        match self {
            Self::Denied => "Denied",
            Self::Session => "Allowed for this session",
            Self::Always => "Always allowed",
        }
    }
}

#[derive(Clone)]
pub struct PermissionGrant {
    what: String,
    who: String,
    reach: Vec<String>,
    answer: Signal<Option<Grant>>,
    on_answer: Rc<dyn Fn(Grant)>,
}

impl PermissionGrant {
    /// `what` is asked for by `who`. `reach` spells out what that includes.
    /// Once `answer` holds one, it is shown in place of the buttons.
    #[must_use]
    pub fn new(
        what: impl Into<String>,
        who: impl Into<String>,
        reach: impl IntoIterator<Item = impl Into<String>>,
        answer: Signal<Option<Grant>>,
        on_answer: impl Fn(Grant) + 'static,
    ) -> Self {
        Self {
            what: what.into(),
            who: who.into(),
            reach: reach.into_iter().map(Into::into).collect(),
            answer,
            on_answer: Rc::new(on_answer),
        }
    }

    fn button(&self, label: &str, grant: Grant, variant: ButtonVariant) -> Widget {
        let (answer, on_answer) = (self.answer.clone(), self.on_answer.clone());
        Button::new(label)
            .variant(variant)
            .size(ButtonSize::Small)
            .on_press(move || {
                answer.set(Some(grant));
                on_answer(grant);
            })
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let who = format!("Asked for by {}", self.who);
        let reach = self.reach.iter().map(|one| {
            let text = Text::new(one.clone()).style(Theme::text(theme.muted_foreground));
            let dot: Widget = SizedBox::new()
                .width(12.0)
                .child(
                    Center::new(icon(Glyph::Dot, 5.0, theme.muted_foreground)).height_factor(1.0),
                )
                .into();
            Row::new([dot, Expanded::new(text).into()])
                .spacing(8.0)
                .into()
        });
        let foot = self.answer.get().map_or_else(
            || {
                Row::new([
                    self.button("Deny", Grant::Denied, ButtonVariant::Ghost),
                    self.button("This session", Grant::Session, ButtonVariant::Outline),
                    self.button("Always", Grant::Always, ButtonVariant::Primary),
                ])
                .main_axis_alignment(MainAxisAlignment::End)
                .spacing(8.0)
                .into()
            },
            |grant| {
                let text = Text::new(grant.receipt()).style(Theme::label(theme.card_foreground));
                Semantics::new(text).live_region(true).into()
            },
        );
        let parts = [
            heading(theme, &self.what, Some(&who)),
            stack(reach, 6.0),
            foot,
        ];
        panel(theme, &self.what, stack(parts, 16.0))
    }
}

impl From<PermissionGrant> for Widget {
    fn from(value: PermissionGrant) -> Self {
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
