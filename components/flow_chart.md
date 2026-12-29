# Flow chart

Steps with arrows between them. The way through a step lights up when it is pointed at.

```sh
cargo incular add flow_chart
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, pointer, pressable, theme

## Usage

```rust
use crate::ui::flow_chart::{FlowArrow, FlowChart, FlowShape, FlowStep};
use incular::prelude::*;

pub fn preview() -> Widget {
    FlowChart::new(
        "How an order is sent",
        [
            FlowStep::new("Order comes in", 1.0, 0.0).shape(FlowShape::End),
            FlowStep::new("In stock?", 1.0, 1.0).shape(FlowShape::Choice),
            FlowStep::new("Order more", 0.0, 2.0),
            FlowStep::new("Pack it", 1.0, 2.0),
            FlowStep::new("Tell the customer", 0.0, 3.0),
            FlowStep::new("Send it", 1.0, 3.0).shape(FlowShape::End),
        ],
        [
            FlowArrow::new(0, 1),
            FlowArrow::new(1, 2).label("No"),
            FlowArrow::new(1, 3).label("Yes"),
            FlowArrow::new(2, 4),
            FlowArrow::new(3, 5),
        ],
    )
    .into()
}
```

## ui/flow_chart.rs

```rust
//! Steps with arrows between them. The way through a step lights up when it is
//! pointed at.

use super::{
    drawing::{behind, bounds, fade, filling, stroke},
    letters::position,
    motion::Looping,
    pointer::Shown,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{
    config::Clip, painting::CornerRadii, prelude::*, rendering::FillRule, widgets::ExcludeSemantics,
};
use std::{rc::Rc, sync::Arc, time::Duration};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum FlowShape {
    #[default]
    Step,
    /// Where it starts and ends.
    End,
    /// A question with several ways on.
    Choice,
}

/// A step in a column and a row, both counted from 0. Halves are allowed.
#[derive(Clone, Debug, PartialEq)]
pub struct FlowStep {
    pub label: String,
    pub shape: FlowShape,
    pub at: Offset,
}

impl FlowStep {
    #[must_use]
    pub fn new(label: impl Into<String>, column: f32, row: f32) -> Self {
        Self {
            label: label.into(),
            shape: FlowShape::default(),
            at: Offset::new(column, row),
        }
    }

    #[must_use]
    pub const fn shape(mut self, shape: FlowShape) -> Self {
        self.shape = shape;
        self
    }
}

/// An arrow from one step to another, by their numbers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FlowArrow {
    pub from: usize,
    pub to: usize,
    pub label: String,
}

impl FlowArrow {
    #[must_use]
    pub const fn new(from: usize, to: usize) -> Self {
        Self {
            from,
            to,
            label: String::new(),
        }
    }

    /// What is written beside it, such as the answer to a question.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }
}

/// The steps go from the top to the bottom.
#[derive(Clone)]
pub struct FlowChart {
    label: String,
    steps: Rc<[FlowStep]>,
    arrows: Rc<[FlowArrow]>,
}

const STEP: Size = Size {
    width: 124.0,
    height: 46.0,
};
const GAP: Size = Size {
    width: 28.0,
    height: 44.0,
};

impl FlowChart {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        steps: impl IntoIterator<Item = FlowStep>,
        arrows: impl IntoIterator<Item = FlowArrow>,
    ) -> Self {
        Self {
            label: label.into(),
            steps: steps.into_iter().collect(),
            arrows: arrows.into_iter().collect(),
        }
    }

    fn size(&self) -> Size {
        let far = |find: fn(&FlowStep) -> f32| self.steps.iter().map(find).fold(0.0, f32::max);
        Size::new(
            far(|step| step.at.x).mul_add(STEP.width + GAP.width, STEP.width),
            far(|step| step.at.y).mul_add(STEP.height + GAP.height, STEP.height),
        )
    }

    fn place(step: &FlowStep) -> Offset {
        Offset::new(
            step.at.x * (STEP.width + GAP.width),
            step.at.y * (STEP.height + GAP.height),
        )
    }

    /// The points of an arrow: straight down, or around a corner.
    fn way(&self, arrow: &FlowArrow) -> Vec<Offset> {
        let [Some(from), Some(to)] = [arrow.from, arrow.to].map(|step| self.steps.get(step)) else {
            return Vec::new();
        };
        let (start, goal) = (Self::place(from), Self::place(to));
        let half = STEP.width / 2.0;
        let top = Offset::new(goal.x + half, goal.y);
        let middle = start.y + STEP.height / 2.0;
        if (start.x - goal.x).abs() < 1.0 && goal.y > start.y {
            vec![Offset::new(top.x, start.y + STEP.height), top]
        } else if goal.y > start.y && from.shape == FlowShape::Choice {
            // Out of the side of a question, and down.
            let side = if goal.x > start.x { STEP.width } else { 0.0 };
            vec![
                Offset::new(start.x + side, middle),
                Offset::new(top.x, middle),
                top,
            ]
        } else if goal.y > start.y {
            let turn = goal.y - GAP.height / 2.0;
            vec![
                Offset::new(start.x + half, start.y + STEP.height),
                Offset::new(start.x + half, turn),
                Offset::new(top.x, turn),
                top,
            ]
        } else {
            // Back up, into the side of an earlier step.
            let side = if start.x > goal.x { STEP.width } else { 0.0 };
            let into = Offset::new(goal.x + side, goal.y + STEP.height / 2.0);
            vec![
                Offset::new(start.x + half, start.y),
                Offset::new(start.x + half, into.y),
                into,
            ]
        }
    }

    /// The steps that lead to one, and those that come after it.
    fn through(&self, step: usize) -> Vec<usize> {
        let mut found = vec![step];
        for back in [true, false] {
            let mut open = vec![step];
            while let Some(at) = open.pop() {
                for arrow in &*self.arrows {
                    let (here, next) = if back {
                        (arrow.to, arrow.from)
                    } else {
                        (arrow.from, arrow.to)
                    };
                    if here == at && !found.contains(&next) {
                        found.push(next);
                        open.push(next);
                    }
                }
            }
        }
        found
    }

    fn step(&self, index: usize, lit: bool, at: &Shown) -> Widget {
        let step = self.steps[index].clone();
        let leads = self.arrows.iter().filter(|arrow| arrow.from == index);
        let leads = leads.filter_map(|arrow| {
            let to = &self.steps.get(arrow.to)?.label;
            Some(if arrow.label.is_empty() {
                format!("to {to}")
            } else {
                format!("{}: to {to}", arrow.label)
            })
        });
        let leads = leads.collect::<Vec<_>>().join(", ");
        let (press, place) = (at.clone(), Self::place(&step));
        let shown = Pressable::new(step.label.clone(), move |theme, _| {
            let outline = Outline {
                shape: step.shape,
                fill: match step.shape {
                    FlowShape::End => theme.primary,
                    FlowShape::Step => theme.card,
                    FlowShape::Choice => theme.muted,
                },
                line: if lit { theme.input } else { theme.border },
            };
            let ink = match step.shape {
                FlowShape::End => theme.primary_foreground,
                _ => theme.foreground,
            };
            let label = Text::new(step.label.clone())
                .style(Theme::small(ink))
                .align(TextAlign::Center)
                .max_lines(Some(2));
            let sides = if step.shape == FlowShape::Choice {
                22.0
            } else {
                8.0
            };
            let label = Padding::new(EdgeInsets::symmetric(sides, 0.0), Center::new(label));
            let step = behind(label, outline, draw_step);
            let step = SizedBox::new()
                .width(STEP.width)
                .height(STEP.height)
                .child(step);
            Opacity::new(if lit { 1.0 } else { 0.35 }, step).into()
        });
        let shown = shown
            .radius(10.0)
            .semantics(move |semantics| semantics.description(leads.clone()))
            .on_press(move || press.press(index));
        Positioned::new(at.watch(index, shown))
            .left(place.x)
            .top(place.y)
            .into()
    }

    fn build(&self, at: &Shown, theme: &Theme) -> Widget {
        let size = self.size();
        let lit = at.get().map(|step| self.through(step));
        let is_lit = |step: usize| lit.as_ref().is_none_or(|lit| lit.contains(&step));
        let ways: Vec<(Vec<Offset>, bool)> = self
            .arrows
            .iter()
            .map(|arrow| (self.way(arrow), is_lit(arrow.from) && is_lit(arrow.to)))
            .collect();
        let chosen = lit.is_some();
        let (line, strong) = (theme.muted_foreground, theme.foreground);
        let arrows = Looping::new(Duration::from_millis(900), move |phase| {
            let arrows = Arrows {
                ways: ways.clone(),
                chosen,
                phase,
                line,
                strong,
            };
            filling(arrows, draw_arrows)
        });
        let arrows = arrows.still(0.0).paused(!chosen);
        let labels = self.arrows.iter().filter(|arrow| !arrow.label.is_empty());
        let labels = labels.filter_map(|arrow| {
            let way = self.way(arrow);
            let from = *way.first()?;
            let down = (way.get(1)?.x - from.x).abs() < 1.0;
            let forward = way.get(1)?.x > from.x;
            let label = Text::new(arrow.label.clone())
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1));
            let left = if down {
                from.x + 8.0
            } else if forward {
                from.x + 6.0
            } else {
                from.x - 28.0
            };
            let top = if down { from.y + 6.0 } else { from.y - 20.0 };
            let label = ExcludeSemantics::new(label);
            Some(Widget::from(Positioned::new(label).left(left).top(top)))
        });
        let arrows = Positioned::fill(ExcludeSemantics::new(arrows));
        let layers = std::iter::once(Widget::from(arrows)).chain(labels);
        let steps = (0..self.steps.len()).map(|step| self.step(step, is_lit(step), at));
        let chart = Stack::new(layers.chain(steps)).clip_behavior(Clip::None);
        let chart = SizedBox::new()
            .width(size.width)
            .height(size.height)
            .child(chart);
        Semantics::new(chart)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

#[derive(PartialEq)]
struct Outline {
    shape: FlowShape,
    fill: Color,
    line: Color,
}

fn draw_step(step: &Outline, canvas: &mut Canvas, size: Size) {
    let at = |x: f32, y: f32| {
        Offset::new(
            x.mul_add(size.width - 1.0, 0.5),
            y.mul_add(size.height - 1.0, 0.5),
        )
    };
    let round = match step.shape {
        FlowShape::Step => 8.0,
        FlowShape::End => size.height / 2.0,
        FlowShape::Choice => {
            // A diamond that is cut off, so that its words have room.
            let side = 16.0 / size.width;
            let points = [
                at(side, 0.0),
                at(1.0 - side, 0.0),
                at(1.0, 0.5),
                at(1.0 - side, 1.0),
                at(side, 1.0),
                at(0.0, 0.5),
            ];
            let mut path = Path::builder();
            path.add_polygon(&points, true);
            let path = Arc::new(path.build());
            let fill = Paint::new().color(step.fill);
            canvas.draw_path(path.clone(), &fill, FillRule::NonZero);
            canvas.draw_path(path, &stroke(step.line, 1.0), FillRule::NonZero);
            return;
        }
    };
    let shape = RRect::new(bounds(size, 0.5), CornerRadii::uniform(round));
    canvas.draw_rrect(shape, &Paint::new().color(step.fill));
    canvas.draw_rrect(shape, &stroke(step.line, 1.0));
}

#[derive(PartialEq)]
struct Arrows {
    /// Each with whether it is on the way that lights up.
    ways: Vec<(Vec<Offset>, bool)>,
    chosen: bool,
    phase: f32,
    line: Color,
    strong: Color,
}

fn draw_arrows(arrows: &Arrows, canvas: &mut Canvas, _: Size) {
    for (way, lit) in &arrows.ways {
        let color = match (arrows.chosen, lit) {
            (false, _) => arrows.line,
            (true, true) => mix(arrows.line, arrows.strong, 70),
            (true, false) => fade(arrows.line, 0.3),
        };
        let [.., before, end] = way.as_slice() else {
            continue;
        };
        for pair in way.windows(2) {
            canvas.draw_line(pair[0], pair[1], &stroke(color, 1.4));
        }
        let angle = (end.y - before.y).atan2(end.x - before.x);
        for side in [-0.5_f32, 0.5] {
            let back = angle + std::f32::consts::PI + side;
            let tip = Offset::new(
                back.cos().mul_add(7.0, end.x),
                back.sin().mul_add(7.0, end.y),
            );
            canvas.draw_line(tip, *end, &stroke(color, 1.4));
        }
        if arrows.chosen && *lit {
            // Points that run along the way.
            let long: f32 = way.windows(2).map(length).sum();
            for index in 0..3_usize {
                let far = (position(index) / 3.0 + arrows.phase / 3.0).fract() * long;
                if let Some(at) = along(way, far) {
                    canvas.draw_circle(at, 2.4, &Paint::new().color(arrows.strong));
                }
            }
        }
    }
}

fn length(pair: &[Offset]) -> f32 {
    (pair[1].x - pair[0].x).hypot(pair[1].y - pair[0].y)
}

/// The point of a way so far from its start.
fn along(way: &[Offset], far: f32) -> Option<Offset> {
    let mut left = far;
    way.windows(2).find_map(|pair| {
        let long = length(pair);
        if left > long {
            left -= long;
            return None;
        }
        let share = left / long.max(f32::EPSILON);
        Some(Offset::new(
            (pair[1].x - pair[0].x).mul_add(share, pair[0].x),
            (pair[1].y - pair[0].y).mul_add(share, pair[0].y),
        ))
    })
}

impl From<FlowChart> for Widget {
    fn from(value: FlowChart) -> Self {
        Self::with_mounted_value(Shown::default, move |at, context| {
            value.build(at, &Theme::of(context))
        })
    }
}
```
