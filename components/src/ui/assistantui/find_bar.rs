//! Finds a word in a long conversation, and goes from hit to hit.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    marks::{Mark, mark},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// The words that are searched, turn by turn. Enter goes to the next hit.
#[derive(Clone)]
pub struct FindBar {
    turns: Rc<[String]>,
    on_go: Rc<dyn Fn(usize)>,
}

struct Local {
    query: TextEditingController,
    /// What is searched for, as it was typed.
    wanted: Signal<String>,
    hit: Signal<usize>,
}

impl FindBar {
    /// `on_go` gets the index of the turn with a hit.
    #[must_use]
    pub fn new(
        turns: impl IntoIterator<Item = impl Into<String>>,
        on_go: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            turns: turns.into_iter().map(Into::into).collect(),
            on_go: Rc::new(on_go),
        }
    }

    /// The turns with `query` in them, whatever the case of its letters.
    #[must_use]
    pub fn hits(&self, query: &str) -> Vec<usize> {
        let query = query.trim().to_lowercase();
        if query.is_empty() {
            return Vec::new();
        }
        let turns = self.turns.iter().enumerate();
        turns
            .filter(|(_, turn)| turn.to_lowercase().contains(&query))
            .map(|(index, _)| index)
            .collect()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let hits: Rc<[usize]> = self.hits(&local.wanted.get()).into();
        let (count, now) = (hits.len(), local.hit.get());
        let step = |by: usize| {
            let (hits, hit) = (Rc::clone(&hits), local.hit.clone());
            let on_go = Rc::clone(&self.on_go);
            move || {
                if !hits.is_empty() {
                    let next = (hit.get_untracked() + by) % hits.len();
                    hit.set(next);
                    if let Some(turn) = hits.get(next) {
                        on_go(*turn);
                    }
                }
            }
        };
        let (wanted, first) = (local.wanted.clone(), local.hit.clone());
        let (value, enter) = (self.clone(), step(1));
        let gray = theme.muted_foreground;
        let field = Input::new("Find", local.query.clone())
            .placeholder("Find in this conversation")
            .leading(mark(Mark::Search, 14.0, gray))
            .on_change(move |text| {
                first.set(0);
                let hits = value.hits(&text);
                wanted.set(text);
                if let Some(hit) = hits.first() {
                    (value.on_go)(*hit);
                }
            })
            .on_submit(move |_| enter());
        let said = match (local.wanted.get().trim().is_empty(), count) {
            (true, _) => String::new(),
            (false, 0) => "None".to_owned(),
            (false, count) => format!("{} of {count}", now + 1),
        };
        let said = Text::new(said).style(Theme::small(gray));
        let said = Semantics::new(said).live_region(true);
        let button = |label: &str, glyph: Glyph| {
            Button::icon(label, move |color| icon(glyph, 14.0, color))
                .variant(ButtonVariant::Ghost)
                .enabled(count > 1)
        };
        Row::new([
            Expanded::new(field).into(),
            Widget::from(said),
            button("Previous hit", Glyph::ChevronUp)
                .on_press(step(count.saturating_sub(1)))
                .into(),
            button("Next hit", Glyph::ChevronDown)
                .on_press(step(1))
                .into(),
        ])
        .spacing(6.0)
        .into()
    }
}

impl From<FindBar> for Widget {
    fn from(value: FindBar) -> Self {
        let local = || Local {
            query: TextEditingController::new(),
            wanted: Signal::new(String::new()),
            hit: Signal::new(0),
        };
        Self::with_mounted_value(local, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
