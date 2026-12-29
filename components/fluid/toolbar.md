# Toolbar

Buttons and switches in a row with one Tab stop and a light that glides between them.

```sh
cargo incular add fluid/toolbar
```

- Works with incular 0.1.6
- Also adds: icon, pointer, pressable, roving, theme, tooltip

## Usage

```rust
use crate::ui::{
    fluid::toolbar::{Tool, Toolbar},
    icons::lucide, vector::{Vector, vector},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let draw = |icon: Vector| move |color| vector(icon, 16.0, color);
    Toolbar::new(
        "Text",
        [
            Tool::switch("Bold", draw(lucide::BOLD), Signal::new(true)),
            Tool::switch("Italic", draw(lucide::ITALIC), Signal::new(false)),
            Tool::switch("Underline", draw(lucide::UNDERLINE), Signal::new(false)),
            Tool::new("Link", draw(lucide::LINK), || {}).apart(),
            Tool::new("List", draw(lucide::LIST_ORDERED), || {}),
            Tool::new("Undo", draw(lucide::UNDO_2), || {}).apart(),
            Tool::new("Redo", draw(lucide::REDO_2), || {}).enabled(false),
        ],
    )
    .into()
}
```

Its icons: `cargo incular add icons/lucide/bold icons/lucide/italic icons/lucide/link icons/lucide/list-ordered icons/lucide/redo-2 icons/lucide/underline icons/lucide/undo-2`

## ui/fluid/toolbar.rs

```rust
//! Buttons and switches in a row with one Tab stop and a light that glides
//! between them.

use super::super::{
    icon::{Glyph, icon},
    pointer::Shown,
    pressable::Pressable,
    roving::{Direction, step},
    theme::Theme,
    tooltip::Tooltip,
};
use incular::{
    prelude::*,
    widgets::{AnimatedPositioned, BuildContext},
};
use std::{cell::RefCell, rc::Rc, time::Duration};

type Draw = Rc<dyn Fn(Color) -> Widget>;

#[derive(Clone)]
enum Does {
    Press(Rc<dyn Fn()>),
    Switch(Signal<bool>),
}

/// One thing in a [`Toolbar`].
#[derive(Clone)]
pub struct Tool {
    label: String,
    draw: Draw,
    does: Does,
    enabled: bool,
    apart: bool,
}

impl Tool {
    /// `label` is its name and its hint; `draw` draws its icon, 16 wide.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        draw: impl Fn(Color) -> Widget + 'static,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            draw: Rc::new(draw),
            does: Does::Press(Rc::new(on_press)),
            enabled: true,
            apart: false,
        }
    }

    /// One that stays pressed while `on` is true.
    #[must_use]
    pub fn switch(
        label: impl Into<String>,
        draw: impl Fn(Color) -> Widget + 'static,
        on: Signal<bool>,
    ) -> Self {
        Self {
            does: Does::Switch(on),
            ..Self::new(label, draw, || {})
        }
    }

    /// Defaults to true.
    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Puts a line before it.
    #[must_use]
    pub const fn apart(mut self) -> Self {
        self.apart = true;
        self
    }
}

/// How large a tool is.
const SIDE: f32 = 32.0;
const GAP: f32 = 2.0;
/// What a line between two tools takes up.
const LINE: f32 = 13.0;

/// The arrow keys go from tool to tool.
#[derive(Clone)]
pub struct Toolbar {
    label: String,
    tools: Rc<[Tool]>,
}

#[derive(Default)]
struct Local {
    nodes: RefCell<Vec<FocusNode>>,
    pointed: Shown,
}

impl Toolbar {
    #[must_use]
    pub fn new(label: impl Into<String>, tools: impl IntoIterator<Item = Tool>) -> Self {
        Self {
            label: label.into(),
            tools: tools.into_iter().collect(),
        }
    }

    /// How far each tool is from the left.
    fn places(&self) -> Vec<f32> {
        let mut from = 0.0;
        let places = self.tools.iter().enumerate().map(|(index, tool)| {
            if index > 0 {
                from += SIDE + GAP;
            }
            if tool.apart {
                from += LINE;
            }
            from
        });
        places.collect()
    }

    fn tool(&self, index: usize, stop: &Signal<usize>, nodes: &Rc<[FocusNode]>) -> Pressable {
        let tool = &self.tools[index];
        let on = match &tool.does {
            Does::Press(_) => None,
            Does::Switch(on) => Some(on.get()),
        };
        let (draw, enabled, does) = (tool.draw.clone(), tool.enabled, tool.does.clone());
        let steps: Vec<bool> = self.tools.iter().map(|tool| tool.enabled).collect();
        let (nodes, moved, pressed) = (nodes.clone(), stop.clone(), stop.clone());
        Pressable::new(tool.label.clone(), move |theme, state| {
            let color = if state.hovered || on == Some(true) {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let back = if on == Some(true) {
                theme.accent
            } else {
                Color::rgba(0, 0, 0, 0)
            };
            let tool = Container::new()
                .width(SIDE)
                .height(SIDE)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(back)
                        .border_radius(BorderRadius::circular(8.0)),
                )
                .child(draw(color));
            Opacity::new(if enabled { 1.0 } else { 0.4 }, tool).into()
        })
        .radius(8.0)
        .enabled(enabled)
        .focus_node(nodes[index].clone())
        .skip_traversal(stop.get() != index)
        .semantics(move |semantics| match on {
            Some(on) => semantics.toggled(on),
            None => semantics,
        })
        .on_key(move |event| {
            let next = step(
                event.code,
                Some(index),
                &steps,
                Direction::Horizontal,
                TextDirection::Ltr,
            );
            let Some(next) = next else { return false };
            moved.set(next);
            nodes[next].request_focus();
            true
        })
        .on_press(move || {
            pressed.set(index);
            match &does {
                Does::Press(press) => press(),
                Does::Switch(on) => on.update(|on| *on = !*on),
            }
        })
    }

    fn build(&self, local: &Local, stop: &Signal<usize>, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let nodes: Rc<[FocusNode]> = {
            let mut nodes = local.nodes.borrow_mut();
            nodes.resize_with(self.tools.len(), FocusNode::new);
            nodes.iter().cloned().collect()
        };
        let places = self.places();
        let wide = places.last().map_or(0.0, |last| last + SIDE);
        let mut layers: Vec<Widget> = Vec::new();
        let pointed = local.pointed.get();
        let lit = pointed.filter(|&index| self.tools[index].enabled);
        let light = Container::new().decoration(
            BoxDecoration::new()
                .color(theme.accent)
                .border_radius(BorderRadius::circular(8.0)),
        );
        if let Some(index) = lit {
            layers.push(
                AnimatedPositioned::new(Duration::from_millis(140), light)
                    .left(places[index])
                    .top(0.0)
                    .width(SIDE)
                    .height(SIDE)
                    .into(),
            );
        }
        for (index, tool) in self.tools.iter().enumerate() {
            if tool.apart {
                let line = Container::new().color(theme.border);
                let line = Positioned::new(line)
                    .left(places[index] - LINE.midpoint(1.0))
                    .top(6.0)
                    .width(1.0)
                    .height(SIDE - 12.0);
                layers.push(line.into());
            }
            let drawn = self.tool(index, stop, &nodes);
            let drawn = local.pointed.watch(index, drawn);
            let drawn = Tooltip::new(tool.label.clone(), drawn);
            layers.push(Positioned::new(drawn).left(places[index]).top(0.0).into());
        }
        let tools = SizedBox::new()
            .width(wide)
            .height(SIDE)
            .child(Stack::new(layers));
        let bar = Container::new()
            .padding(EdgeInsets::all(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(tools);
        Semantics::new(bar)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// A [`Tool`]'s icon from the glyphs that the components have.
pub fn glyph(glyph: Glyph) -> impl Fn(Color) -> Widget {
    move |color| icon(glyph, 16.0, color)
}

impl From<Toolbar> for Widget {
    fn from(value: Toolbar) -> Self {
        let first = value.tools.iter().position(|tool| tool.enabled);
        Self::with_mounted_value_and_deactivate(
            move || (Local::default(), Signal::new(first.unwrap_or(0))),
            move |(local, stop), context| value.build(local, stop, context),
            |_| {},
        )
    }
}

// Adapted from Fluid Functionalism, <https://github.com/mickadesign/fluid-functionalism>, under the MIT License:
//
// Copyright (c) 2026 Micka Touillaud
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
