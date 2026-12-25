# Agent lanes

What several agents did at the same time, each in a lane.

```sh
cargo incular add kokonutui/agent_lanes
```

- Works with incular 0.1.6
- Also adds: pressable, theme

## Usage

```rust
use crate::ui::kokonutui::agent_lanes::{AgentLanes, Lane, LaneStep, StepState};
use incular::prelude::*;

pub fn preview() -> Widget {
    AgentLanes::new(
        "Add search to the docs",
        [
            Lane::new(
                "Planner",
                [
                    LaneStep::new("Read the issue", 0.0, 6.0),
                    LaneStep::new("Split the work", 6.0, 11.0),
                ],
            ),
            Lane::new(
                "Backend",
                [
                    LaneStep::new("Index the pages", 11.0, 24.0),
                    LaneStep::new("Tests", 24.0, 30.0).state(StepState::Failed),
                    LaneStep::new("Fix", 30.0, 38.0),
                ],
            ),
            Lane::new(
                "Interface",
                [
                    LaneStep::new("Search box", 11.0, 27.0),
                    LaneStep::new("Results", 27.0, 40.0).state(StepState::Running),
                ],
            ),
        ],
    )
    .into()
}
```

## ui/kokonutui/agent_lanes.rs

```rust
//! What several agents did at the same time, each in a lane.

use super::super::{
    pressable::Pressable,
    theme::{Theme, hex, mix},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::rc::Rc;

/// How a step went.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum StepState {
    #[default]
    Done,
    Running,
    Failed,
}

impl StepState {
    const fn look(self) -> (&'static str, Color) {
        match self {
            Self::Done => ("done", hex(0x0022_c55e)),
            Self::Running => ("running", hex(0x003b_82f6)),
            Self::Failed => ("failed", hex(0x00ef_4444)),
        }
    }
}

#[derive(Clone, Debug)]
pub struct LaneStep {
    name: String,
    start: f32,
    end: f32,
    state: StepState,
}

impl LaneStep {
    /// It goes from one time to another, in seconds.
    #[must_use]
    pub fn new(name: impl Into<String>, start: f32, end: f32) -> Self {
        Self {
            name: name.into(),
            start,
            end,
            state: StepState::Done,
        }
    }

    #[must_use]
    pub const fn state(mut self, state: StepState) -> Self {
        self.state = state;
        self
    }

    fn time(&self) -> String {
        format!("{:.1} s", self.end - self.start)
    }
}

#[derive(Clone, Debug)]
pub struct Lane {
    agent: String,
    steps: Vec<LaneStep>,
}

impl Lane {
    #[must_use]
    pub fn new(agent: impl Into<String>, steps: impl IntoIterator<Item = LaneStep>) -> Self {
        Self {
            agent: agent.into(),
            steps: steps.into_iter().collect(),
        }
    }
}

/// Press a step to read about it below.
#[derive(Clone)]
pub struct AgentLanes {
    task: String,
    lanes: Rc<[Lane]>,
    width: f32,
}

const NAMES: f32 = 84.0;
const ROW: f32 = 34.0;

impl AgentLanes {
    #[must_use]
    pub fn new(task: impl Into<String>, lanes: impl IntoIterator<Item = Lane>) -> Self {
        Self {
            task: task.into(),
            lanes: lanes.into_iter().collect(),
            width: 420.0,
        }
    }

    /// Defaults to 420.
    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = width;
        self
    }

    fn step(
        at: [usize; 2],
        step: &LaneStep,
        scale: f32,
        chosen: &Signal<Option<[usize; 2]>>,
    ) -> Widget {
        let on = chosen.get() == Some(at);
        let (look, choose) = (step.clone(), chosen.clone());
        let (word, color) = step.state.look();
        let width = (step.end - step.start).mul_add(scale, -2.0).max(8.0);
        let said = format!("{word}, {}", step.time());
        let button = Pressable::new(step.name.clone(), move |theme, state| {
            let light = if on || state.hovered { 80 } else { 100 };
            let fill = mix(theme.background, color, 125 - light);
            let edge = if on { theme.foreground } else { color };
            let name = Text::new(look.name.clone())
                .style(Theme::small(theme.foreground).font_size(11.0))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            Container::new()
                .width(width)
                .height(ROW - 10.0)
                .padding(EdgeInsets::symmetric(6.0, 0.0))
                .alignment(Alignment::CENTER_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, edge))
                        .border_radius(BorderRadius::circular(6.0)),
                )
                .child(name)
                .into()
        })
        .radius(6.0)
        .semantics(move |semantics| semantics.toggled(on).description(said.clone()))
        .on_press(move || {
            choose.set((!on).then_some(at));
        });
        Positioned::new(button)
            .left(step.start * scale)
            .top(5.0)
            .into()
    }

    fn build(&self, chosen: &Signal<Option<[usize; 2]>>, theme: &Theme) -> Widget {
        let steps = self.lanes.iter().flat_map(|lane| &lane.steps);
        let end = steps.map(|step| step.end).fold(1.0, f32::max);
        let scale = (self.width - NAMES) / end;
        let faint = || Theme::small(theme.muted_foreground);
        let lanes = self.lanes.iter().enumerate().map(|(row, lane)| {
            let steps = lane.steps.iter().enumerate();
            let steps = steps.map(|(at, step)| Self::step([row, at], step, scale, chosen));
            let name = Text::new(lane.agent.clone())
                .style(Theme::small(theme.foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let line = SizedBox::new()
                .width(self.width - NAMES)
                .height(ROW)
                .child(Stack::new(steps));
            let line = Row::new([
                Widget::from(SizedBox::new().width(NAMES).child(name)),
                line.into(),
            ]);
            Container::new()
                .decoration(BoxDecoration::new().border(Border {
                    top: BorderSide::solid(theme.border, 1.0),
                    ..Border::default()
                }))
                .child(line)
        });
        let marks = (0_u8..5).map(|mark| {
            let part = f32::from(mark) / 4.0;
            let mark = Text::new(format!("{:.0} s", part * end)).style(faint());
            let mark = FractionalTranslation::new(Offset::new(-part, 0.0), mark);
            Positioned::new(mark)
                .left(part * (self.width - NAMES))
                .top(0.0)
        });
        let marks = SizedBox::new()
            .width(self.width - NAMES)
            .height(18.0)
            .child(Stack::new(marks));
        let marks = Padding::new(EdgeInsets::only(NAMES, 0.0, 0.0, 0.0), marks);
        let about = chosen.get().and_then(|[row, at]| {
            let lane = self.lanes.get(row)?;
            let step = lane.steps.get(at)?;
            let (word, _) = step.state.look();
            Some(format!(
                "{}: {}, {word} after {}",
                lane.agent,
                step.name,
                step.time()
            ))
        });
        let agents = match self.lanes.len() {
            1 => "1 agent".to_owned(),
            count => format!("{count} agents"),
        };
        let about = about.unwrap_or_else(|| format!("{agents}, {end:.1} s"));
        let about = Semantics::new(Text::new(about).style(faint())).live_region(true);
        let title = Text::new(self.task.clone()).style(Theme::label(theme.foreground));
        let parts = [title.into(), Widget::from(ExcludeSemantics::new(marks))]
            .into_iter()
            .chain(lanes.map(Into::into))
            .chain([about.into()]);
        let all = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0);
        SizedBox::new().width(self.width).child(all).into()
    }
}

impl From<AgentLanes> for Widget {
    fn from(value: AgentLanes) -> Self {
        Self::with_mounted_value(
            || Signal::new(None),
            move |chosen, context| value.build(chosen, &Theme::of(context)),
        )
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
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
