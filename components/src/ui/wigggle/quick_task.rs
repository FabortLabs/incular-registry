//! Writes down a task before it is forgotten.

use super::{
    super::{
        button::{Button, ButtonSize},
        select::{Select, SelectOption},
        textarea::Textarea,
        theme::Theme,
    },
    tile::{Shape, header, tile},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone)]
pub struct QuickTask {
    title: String,
    states: Rc<[String]>,
    on_add: Rc<dyn Fn(String, usize)>,
}

struct Local {
    text: TextEditingController,
    state: Signal<Option<usize>>,
}

impl QuickTask {
    /// `states` are what a task can be, such as "To do" and "Doing". `on_add`
    /// gets the text, and which state was chosen.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        states: impl IntoIterator<Item = impl Into<String>>,
        on_add: impl Fn(String, usize) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            states: states.into_iter().map(Into::into).collect(),
            on_add: Rc::new(on_add),
        }
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let field = Textarea::new("Task", local.text.clone())
            .lines(3, 3)
            .input(|input| input.placeholder("Call the plumber"));
        let states = self.states.iter().enumerate();
        let states = states.map(|(index, state)| SelectOption::new(index, state.clone()));
        let state = Select::new("State", local.state.clone(), states);
        let (on_add, text, chosen) = (self.on_add.clone(), local.text.clone(), local.state.clone());
        let add = Button::new("Add")
            .size(ButtonSize::Small)
            .on_press(move || {
                let words = text.text().trim().to_owned();
                if !words.is_empty() {
                    text.clear();
                    on_add(words, chosen.get_untracked().unwrap_or(0));
                }
            });
        let foot = Row::new([Widget::from(Expanded::new(state)), add.into()]).spacing(8.0);
        let content = Column::new([header(theme, &self.title, None), field.into(), foot.into()])
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .cross_axis_alignment(CrossAxisAlignment::Stretch);
        tile(theme, Shape::Wide, content)
    }
}

impl From<QuickTask> for Widget {
    fn from(value: QuickTask) -> Self {
        let local = || Local {
            text: TextEditingController::new(),
            state: Signal::new(Some(0)),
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
