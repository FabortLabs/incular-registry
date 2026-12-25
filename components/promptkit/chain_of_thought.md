# Chain of thought

A chain of an assistant's thoughts, each of which opens to say more.

```sh
cargo incular add promptkit/chain_of_thought
```

- Works with incular 0.1.6
- Also adds: drawing, promptkit/disclosure, theme

## Usage

```rust
use crate::ui::promptkit::chain_of_thought::{ChainOfThought, Thought};
use incular::prelude::*;

pub fn preview() -> Widget {
    let chain = ChainOfThought::new([
        Thought::new(
            "Understood the question",
            ["They want the fastest train that arrives before noon."],
        ),
        Thought::new(
            "Compared the trains",
            ["The 8:02 arrives at 10:47.", "The 9:15 arrives at 12:20."],
        )
        .open(true),
        Thought::new("Settled on the 8:02", ["It leaves an hour to spare."]),
    ]);
    SizedBox::new().width(360.0).child(chain).into()
}
```

## ui/promptkit/chain_of_thought.rs

```rust
//! A chain of an assistant's thoughts, each of which opens to say more.

use super::{
    super::{drawing::drawing, theme::Theme},
    disclosure::{disclosure, unfolded},
};
use incular::{config::Clip, prelude::*};
use std::rc::Rc;

/// One thought. It is closed until the user opens it.
#[derive(Clone, Debug)]
pub struct Thought {
    title: String,
    lines: Vec<String>,
    open: bool,
}

impl Thought {
    /// `lines` show while the thought is open.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        lines: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            title: title.into(),
            lines: lines.into_iter().map(Into::into).collect(),
            open: false,
        }
    }

    /// Whether the thought is open at first.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }
}

#[derive(Clone)]
pub struct ChainOfThought {
    thoughts: Rc<[Thought]>,
}

impl ChainOfThought {
    #[must_use]
    pub fn new(thoughts: impl IntoIterator<Item = Thought>) -> Self {
        Self {
            thoughts: thoughts.into_iter().collect(),
        }
    }
}

/// The width of the dot and the line under it.
const MARK: f32 = 16.0;

fn link(thought: &Thought, last: bool) -> Widget {
    let (thought, first) = (thought.clone(), thought.open);
    Widget::with_mounted_value(
        move || Signal::new(first),
        move |open, context| {
            let theme = Theme::of(context);
            let shown = open.get();
            let signal = open.clone();
            let button = disclosure(&thought.title, shown, false).on_press(move || {
                signal.set(!shown);
            });
            let lines = shown.then(|| {
                let style = Theme::text(theme.muted_foreground);
                let lines = thought.lines.iter();
                Column::new(lines.map(|line| Text::new(line.clone()).style(style.clone())))
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .spacing(6.0)
                    .into()
            });
            let dot = drawing(
                Size::new(MARK, 28.0),
                theme.muted_foreground,
                |color, canvas, size| {
                    let middle = Offset::new(size.width / 2.0, size.height / 2.0);
                    canvas.draw_circle(middle, 4.0, &Paint::new().color(*color));
                },
            );
            let mut layers: Vec<Widget> = Vec::new();
            if !last {
                let line = Container::new().color(theme.border);
                layers.push(
                    PositionedDirectional::new(line)
                        .start(MARK / 2.0 - 0.5)
                        .top(22.0)
                        .bottom(-6.0)
                        .width(1.0)
                        .into(),
                );
            }
            let below = if last { 0.0 } else { 4.0 };
            let content = Padding::new(
                EdgeInsets::only(0.0, 0.0, 0.0, below),
                unfolded(button, lines),
            );
            let row = Row::new([dot, Flexible::new(content).into()])
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(8.0);
            layers.push(row.into());
            Stack::new(layers).clip_behavior(Clip::None).into()
        },
    )
}

impl From<ChainOfThought> for Widget {
    fn from(value: ChainOfThought) -> Self {
        let last = value.thoughts.len().saturating_sub(1);
        let links = value.thoughts.iter().enumerate();
        let column = Column::new(links.map(|(index, thought)| link(thought, index == last)))
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start);
        Semantics::new(column)
            .role(SemanticRole::Group)
            .label("Chain of thought")
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

// Adapted from Prompt Kit, <https://github.com/ibelick/prompt-kit>, under the MIT License:
//
// Copyright (c) 2025 Julien Thibeaut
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
