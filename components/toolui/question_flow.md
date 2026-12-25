# Question flow

A few questions, one at a time.

```sh
cargo incular add toolui/question_flow
```

- Works with incular 0.1.6
- Also adds: button, theme, toolui/choices, toolui/panel

## Usage

```rust
use crate::ui::toolui::{choices::Answer, question_flow::{Question, QuestionFlow}};
use incular::prelude::*;

pub fn preview() -> Widget {
    let questions = [
        Question::new(
            "What are you making?",
            [
                Answer::new("An app").description("For computers or phones"),
                Answer::new("A website"),
                Answer::new("Something else"),
            ],
        )
        .description("This sets up the right template."),
        Question::new(
            "Who works on it?",
            [Answer::new("Only me"), Answer::new("A team")],
        ),
    ];
    let flow = QuestionFlow::new("Your project", questions).on_finish(|_answers| {});
    SizedBox::new().width(400.0).child(flow).into()
}
```

## ui/toolui/question_flow.rs

```rust
//! A few questions, one at a time.

use super::{
    super::{
        button::{Button, ButtonVariant},
        theme::Theme,
    },
    choices::{Answer, choices},
    panel::{fact, heading, panel, stack},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct Question {
    title: String,
    description: Option<String>,
    answers: Rc<[Answer]>,
    several: bool,
}

impl Question {
    #[must_use]
    pub fn new(title: impl Into<String>, answers: impl IntoIterator<Item = Answer>) -> Self {
        Self {
            title: title.into(),
            description: None,
            answers: answers.into_iter().collect(),
            several: false,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Lets people choose more than one answer.
    #[must_use]
    pub fn several(mut self) -> Self {
        self.several = true;
        self
    }

    fn chosen(&self, places: &[usize]) -> String {
        let answers = places.iter().filter_map(|place| self.answers.get(*place));
        let labels: Vec<&str> = answers.map(|answer| answer.label.as_str()).collect();
        labels.join(", ")
    }
}

type OnFinish = Rc<dyn Fn(&[Vec<usize>])>;

/// After the last question it shows all the answers.
#[derive(Clone)]
pub struct QuestionFlow {
    title: String,
    questions: Rc<[Question]>,
    on_finish: Option<OnFinish>,
}

/// The answers so far and the question on show; past the last one, it is
/// finished.
struct Local {
    at: Signal<usize>,
    chosen: Rc<[Signal<Vec<usize>>]>,
}

impl QuestionFlow {
    /// `title` names the answers at the end.
    #[must_use]
    pub fn new(title: impl Into<String>, questions: impl IntoIterator<Item = Question>) -> Self {
        Self {
            title: title.into(),
            questions: questions.into_iter().collect(),
            on_finish: None,
        }
    }

    /// Called with the places of the chosen answers, question by question.
    #[must_use]
    pub fn on_finish(mut self, callback: impl Fn(&[Vec<usize>]) + 'static) -> Self {
        self.on_finish = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme, local: &Local) -> Widget {
        let at = local.at.get();
        let Some((question, chosen)) = self.questions.get(at).zip(local.chosen.get(at)) else {
            return self.summary(theme, local);
        };
        let count = self.questions.len();
        let place = format!("Question {} of {count}", at + 1);
        let last = at + 1 == count;
        let parts = [
            stack(
                [
                    bars(theme, at, count),
                    Text::new(place)
                        .style(Theme::small(theme.muted_foreground))
                        .into(),
                ],
                8.0,
            ),
            heading(theme, &question.title, question.description.as_deref()),
            // A key per question: focus must not stay on an old answer.
            KeyedSubtree::new(
                ValueKey::new(at),
                choices(&question.title, &question.answers, chosen, question.several),
            )
            .into(),
            self.buttons(local, at, last, !chosen.get().is_empty()),
        ];
        panel(theme, &self.title, stack(parts, 16.0))
    }

    fn buttons(&self, local: &Local, at: usize, last: bool, answered: bool) -> Widget {
        let (back, next) = (local.at.clone(), local.at.clone());
        let (chosen, on_finish) = (local.chosen.clone(), self.on_finish.clone());
        let next = Button::new(if last { "Finish" } else { "Next" })
            .enabled(answered)
            .on_press(move || {
                next.set(at + 1);
                if let Some(on_finish) = on_finish.as_ref().filter(|_| last) {
                    let answers: Vec<_> = chosen.iter().map(Signal::get_untracked).collect();
                    on_finish(&answers);
                }
            });
        let mut buttons: Vec<Widget> = Vec::new();
        if at > 0 {
            let back = Button::new("Back")
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    back.set(at - 1);
                });
            buttons.push(back.into());
        }
        buttons.push(Expanded::new(SizedBox::shrink()).into());
        buttons.push(next.into());
        Row::new(buttons).into()
    }

    fn summary(&self, theme: &Theme, local: &Local) -> Widget {
        let answers = self.questions.iter().zip(&*local.chosen);
        let facts: Vec<Widget> = answers
            .map(|(question, chosen)| fact(theme, &question.title, &question.chosen(&chosen.get())))
            .collect();
        let parts = [heading(theme, &self.title, None), stack(facts, 8.0)];
        panel(theme, &self.title, stack(parts, 12.0))
    }
}

/// A bar for each question, filled up to this one.
fn bars(theme: &Theme, at: usize, count: usize) -> Widget {
    let bars = (0..count).map(|index| {
        let color = if index <= at {
            theme.primary
        } else {
            theme.muted
        };
        Expanded::new(
            Container::new().height(6.0).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(3.0)),
            ),
        )
    });
    ExcludeSemantics::new(Row::new(bars).spacing(4.0)).into()
}

impl From<QuestionFlow> for Widget {
    fn from(value: QuestionFlow) -> Self {
        let count = value.questions.len();
        Self::with_mounted_value(
            move || Local {
                at: Signal::new(0),
                chosen: (0..count).map(|_| Signal::new(Vec::new())).collect(),
            },
            move |local, context| value.build(&Theme::of(context), local),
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
```
