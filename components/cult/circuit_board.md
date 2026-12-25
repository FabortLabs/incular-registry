# Circuit board

Parts of a system, joined by lines along which light runs.

```sh
cargo incular add cult/circuit_board
```

- Works with incular 0.1.6
- Also adds: drawing, letters, motion, theme

## Usage

```rust
use crate::ui::{
    cult::circuit_board::{CircuitBoard, CircuitNode},
    icons::lucide, theme::Theme, vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let node = |name, x, y, icon| {
        let look = Builder::new(move |context| vector(icon, 20.0, Theme::of(context).foreground));
        CircuitNode::new(name, Offset::new(x, y), look)
    };
    let nodes = [
        node("People", 0.08, 0.15, lucide::USERS),
        node("Files", 0.08, 0.5, lucide::FILE),
        node("Clock", 0.08, 0.85, lucide::CLOCK),
        node("Server", 0.5, 0.5, lucide::BOT),
        node("Letters", 0.92, 0.25, lucide::SEND),
        node("Archive", 0.92, 0.75, lucide::ARCHIVE),
    ];
    let lines = [[0, 3], [1, 3], [2, 3], [3, 4], [3, 5]];
    CircuitBoard::new("How a request travels", nodes, lines).into()
}
```

Its icons: `cargo incular add icons/lucide/archive icons/lucide/bot icons/lucide/clock icons/lucide/file icons/lucide/send icons/lucide/users`

## ui/cult/circuit_board.rs

```rust
//! Parts of a system, joined by lines along which light runs.

use super::super::{
    drawing::{behind, fade, stroke},
    letters::position,
    motion::Looping,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, sync::Arc, time::Duration};

/// A part of a [`CircuitBoard`].
#[derive(Clone)]
pub struct CircuitNode {
    name: String,
    at: Offset,
    look: Widget,
}

impl CircuitNode {
    /// `at` is its middle, from (0, 0) at the top left to (1, 1).
    #[must_use]
    pub fn new(name: impl Into<String>, at: Offset, look: impl Into<Widget>) -> Self {
        Self {
            name: name.into(),
            at,
            look: look.into(),
        }
    }
}

#[derive(Clone)]
pub struct CircuitBoard {
    label: String,
    size: Size,
    nodes: Rc<[CircuitNode]>,
    lines: Vec<[usize; 2]>,
}

impl CircuitBoard {
    /// `lines` say from which part to which, by their places in `nodes`.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        nodes: impl IntoIterator<Item = CircuitNode>,
        lines: impl IntoIterator<Item = [usize; 2]>,
    ) -> Self {
        Self {
            label: label.into(),
            size: Size::new(360.0, 220.0),
            nodes: nodes.into_iter().collect(),
            lines: lines.into_iter().collect(),
        }
    }

    /// Defaults to 360 by 220.
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    fn place(&self, index: usize) -> Option<Offset> {
        let at = self.nodes.get(index)?.at;
        Some(Offset::new(at.x * self.size.width, at.y * self.size.height))
    }

    /// What is joined with what, for assistive technology.
    fn spoken(&self) -> String {
        let name = |index: usize| self.nodes.get(index).map(|node| node.name.as_str());
        let lines = self
            .lines
            .iter()
            .filter_map(|[from, to]| Some(format!("{} to {}", name(*from)?, name(*to)?)));
        lines.collect::<Vec<_>>().join(", ")
    }

    fn build(&self, theme: Theme) -> Widget {
        let lines = self.lines.iter();
        let lines: Rc<[[Offset; 2]]> = lines
            .filter_map(|[from, to]| Some([self.place(*from)?, self.place(*to)?]))
            .collect();
        let nodes = self.nodes.iter().enumerate().map(|(index, node)| {
            let at = self.place(index).unwrap_or(Offset::ZERO);
            let look = Container::new()
                .width(NODE)
                .height(NODE)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius))
                        .box_shadow(Theme::elevation()),
                )
                .child(Center::new(node.look.clone()));
            Positioned::new(look)
                .left(at.x - NODE / 2.0)
                .top(at.y - NODE / 2.0)
        });
        let nodes: Widget = SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(Stack::new(nodes))
            .into();
        let board = Looping::new(Duration::from_secs(4), move |phase| {
            let traces = Traces {
                lines: lines.clone(),
                line: theme.border,
                light: hex(0x0e_a5_e9),
                phase,
            };
            behind(nodes.clone(), traces, draw)
        })
        .still(0.3);
        Semantics::new(ExcludeSemantics::new(board))
            .role(SemanticRole::Image)
            .label(self.label.clone())
            .value(self.spoken())
            .into()
    }
}

/// How large a part is.
const NODE: f32 = 44.0;

#[derive(PartialEq)]
struct Traces {
    lines: Rc<[[Offset; 2]]>,
    line: Color,
    light: Color,
    phase: f32,
}

/// Along the longer way first, with the corners cut, as on a real board.
fn trace([from, to]: [Offset; 2]) -> Path {
    const CUT: f32 = 10.0;
    let (x, y) = (to.x - from.x, to.y - from.y);
    let cut = CUT.min(x.abs() / 2.0).min(y.abs() / 2.0);
    let middle = f32::midpoint(from.x, to.x);
    let (right, down) = (cut.copysign(x), cut.copysign(y));
    let mut path = Path::builder();
    path.move_to(from);
    if cut > 0.0 {
        path.line_to(Offset::new(middle - right, from.y));
        path.line_to(Offset::new(middle, from.y + down));
        path.line_to(Offset::new(middle, to.y - down));
        path.line_to(Offset::new(middle + right, to.y));
    }
    path.line_to(to);
    path.build()
}

fn draw(traces: &Traces, canvas: &mut Canvas, _: Size) {
    const LENGTH: f32 = 36.0;
    /// The light fades out in this many pieces.
    const PIECES: u8 = 8;
    for (index, line) in traces.lines.iter().enumerate() {
        let path = trace(*line);
        let Some(along) = path.compute_metrics(false).next() else {
            continue;
        };
        let total = along.length();
        canvas.draw_path(Arc::new(path), &stroke(traces.line, 1.5), FillRule::NonZero);
        let late = position(index % 5) / 5.0;
        let head = (traces.phase + late).fract() * (total + LENGTH);
        for piece in 0..PIECES {
            let share = f32::from(piece) / f32::from(PIECES);
            let from = share.mul_add(LENGTH, head - LENGTH);
            let to = (from + LENGTH / f32::from(PIECES)).min(total);
            if to > from.max(0.0) {
                let light = Arc::new(along.extract_path(from.max(0.0), to, true));
                let paint = stroke(fade(traces.light, share), 2.0);
                canvas.draw_path(light, &paint, FillRule::NonZero);
            }
        }
    }
}

impl From<CircuitBoard> for Widget {
    fn from(value: CircuitBoard) -> Self {
        Builder::new(move |context| value.build(Theme::of(context))).into()
    }
}

// Adapted from Cult UI, <https://github.com/nolly-studio/cult-ui>, under the MIT License:
//
// Copyright (c) 2023 Jordan-Gilliam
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
