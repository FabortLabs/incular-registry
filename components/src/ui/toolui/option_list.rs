//! A question with answers to choose from and a button to confirm.

use super::{
    super::{button::Button, theme::Theme},
    choices::{Answer, choices},
    panel::{actions, heading, panel, receipt, stack},
};
use incular::prelude::*;
use std::rc::Rc;

type OnConfirm = Rc<dyn Fn(&[usize])>;

/// The answer is a signal you own, which holds the places of the chosen
/// answers. Once it is set, the card shrinks to a receipt.
#[derive(Clone)]
pub struct OptionList {
    question: String,
    answers: Rc<[Answer]>,
    answer: Signal<Option<Vec<usize>>>,
    several: bool,
    on_confirm: Option<OnConfirm>,
}

impl OptionList {
    #[must_use]
    pub fn new(
        question: impl Into<String>,
        answer: Signal<Option<Vec<usize>>>,
        answers: impl IntoIterator<Item = Answer>,
    ) -> Self {
        Self {
            question: question.into(),
            answers: answers.into_iter().collect(),
            answer,
            several: false,
            on_confirm: None,
        }
    }

    /// Lets people choose more than one.
    #[must_use]
    pub fn several(mut self) -> Self {
        self.several = true;
        self
    }

    #[must_use]
    pub fn on_confirm(mut self, callback: impl Fn(&[usize]) + 'static) -> Self {
        self.on_confirm = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme, chosen: &Signal<Vec<usize>>) -> Widget {
        if let Some(places) = self.answer.get() {
            let names: Vec<&str> = places
                .iter()
                .filter_map(|place| self.answers.get(*place))
                .map(|answer| answer.label.as_str())
                .collect();
            return receipt(theme, true, &names.join(", "), &self.question);
        }
        let count = chosen.get().len();
        let label = if self.several && count > 0 {
            format!("Confirm {count}")
        } else {
            "Confirm".into()
        };
        let (list, places) = (self.clone(), chosen.clone());
        let confirm = Button::new(label).enabled(count > 0).on_press(move || {
            let places = places.get_untracked();
            list.answer.set(Some(places.clone()));
            if let Some(on_confirm) = &list.on_confirm {
                on_confirm(&places);
            }
        });
        let parts = [
            heading(theme, &self.question, None),
            choices(&self.question, &self.answers, chosen, self.several),
            actions([confirm.into()]),
        ];
        panel(theme, &self.question, stack(parts, 12.0))
    }
}

impl From<OptionList> for Widget {
    fn from(value: OptionList) -> Self {
        Self::with_mounted_value(
            || Signal::new(Vec::new()),
            move |chosen, context| value.build(&Theme::of(context), chosen),
        )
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
