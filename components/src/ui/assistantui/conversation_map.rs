//! A rail with a tick for each turn of a conversation, to go to one.

use super::super::{
    evilcharts::chart::float,
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    tooltip::Tooltip,
};
use incular::prelude::*;
use std::{rc::Rc, time::Duration};

/// One turn: who spoke, and how it begins.
#[derive(Clone, Debug)]
pub struct Turn {
    who: String,
    text: String,
}

impl Turn {
    #[must_use]
    pub fn new(who: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            who: who.into(),
            text: text.into(),
        }
    }
}

/// One Tab stop; the arrow keys go from turn to turn.
#[derive(Clone)]
pub struct ConversationMap {
    turns: Rc<[Turn]>,
    now: Signal<usize>,
    on_go: Rc<dyn Fn(usize)>,
}

impl ConversationMap {
    /// `now` is the turn that is read, from 0. `on_go` is told where to
    /// scroll.
    #[must_use]
    pub fn new(
        turns: impl IntoIterator<Item = Turn>,
        now: Signal<usize>,
        on_go: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            turns: turns.into_iter().collect(),
            now,
            on_go: Rc::new(on_go),
        }
    }

    fn tick(&self, index: usize, turn: &Turn) -> Choice {
        const WIDTH: f32 = 32.0;
        let (now, on_go) = (self.now.clone(), Rc::clone(&self.on_go));
        // Long turns get long ticks.
        let long = float(turn.text.chars().count()).min(120.0) / 120.0;
        let long = long.mul_add(12.0, 10.0);
        let label = format!("{}: {}", turn.who, turn.text);
        Choice {
            enabled: true,
            control: Rc::new(move |chosen| {
                Pressable::new(label.clone(), move |theme, state| {
                    let (wide, color) = if chosen {
                        (WIDTH - 4.0, theme.primary)
                    } else if state.hovered {
                        (long + 4.0, theme.foreground)
                    } else {
                        (long, theme.border)
                    };
                    let tick = Container::new().width(wide).height(3.0).decoration(
                        BoxDecoration::new()
                            .color(color)
                            .border_radius(BorderRadius::circular(1.5)),
                    );
                    SizedBox::new()
                        .width(WIDTH)
                        .height(24.0)
                        .child(Align::new(Alignment::CENTER_RIGHT, tick))
                        .into()
                })
                .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(chosen))
            }),
            on_select: Rc::new(move || {
                now.set(index);
                on_go(index);
            }),
        }
    }

    fn build(&self) -> Widget {
        let ticks = self.turns.iter().enumerate();
        let ticks = ticks.map(|(index, turn)| self.tick(index, turn));
        let said: Rc<[String]> = self
            .turns
            .iter()
            .map(|turn| format!("{}: {}", turn.who, turn.text))
            .collect();
        let now = self.now.get();
        let group = RovingGroup::new(Direction::Vertical, ticks, Some(now), move |ticks| {
            let ticks = ticks.into_iter().zip(said.iter());
            let ticks = ticks.map(|(tick, said)| {
                Tooltip::new(said.clone(), tick).delay(Duration::from_millis(200))
            });
            Column::new(ticks).main_axis_size(MainAxisSize::Min).into()
        });
        Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label("Turns")
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<ConversationMap> for Widget {
    fn from(value: ConversationMap) -> Self {
        Builder::new(move |_| value.build()).into()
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
