# Pixel canvas

A grid of pixels to draw in.

```sh
cargo incular add smoothui/pixel_canvas
```

- Works with incular 0.1.6
- Also adds: button, drawing, letters, pressable, theme

## Usage

```rust
use crate::ui::smoothui::pixel_canvas::{PixelCanvas, Pixels};
use incular::prelude::*;

const HEART: [&str; 11] = [
    "............",
    "..00....00..",
    ".0110..0110.",
    "011110011110",
    "014111111110",
    "011111111110",
    ".0111111110.",
    "..01111110..",
    "...011110...",
    "....0110....",
    ".....00.....",
];

pub fn preview() -> Widget {
    let palette = [
        Color::rgba(136, 19, 55, 255),
        Color::rgba(239, 68, 68, 255),
        Color::rgba(245, 158, 11, 255),
        Color::rgba(34, 197, 94, 255),
        Color::rgba(253, 164, 175, 255),
        Color::rgba(59, 130, 246, 255),
    ];
    Widget::with_mounted_value(
        move || Signal::new(Pixels::from_rows(&HEART, &palette)),
        move |pixels, _| {
            PixelCanvas::new("A heart", pixels.clone())
                .palette(palette)
                .pixel_size(20.0)
                .into()
        },
    )
}
```

## Examples

### An empty picture

`Pixels::new` takes the number of columns and rows.

```rust
use crate::ui::smoothui::pixel_canvas::{PixelCanvas, Pixels};
use incular::prelude::*;

pub fn empty() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Pixels::new(24, 12)),
        |pixels, _| {
            PixelCanvas::new("A drawing", pixels.clone())
                .pixel_size(12.0)
                .into()
        },
    )
}
```

## ui/smoothui/pixel_canvas.rs

```rust
//! A grid of pixels to draw in.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::{filling, stroke},
    letters::position,
    pressable::Pressable,
    theme::hex,
};
use incular::{prelude::*, widgets::HitTestBehavior};
use std::rc::Rc;

/// A picture: a colour or nothing for each pixel, row by row.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pixels {
    columns: usize,
    rows: usize,
    colors: Vec<Option<Color>>,
}

impl Pixels {
    #[must_use]
    pub fn new(columns: usize, rows: usize) -> Self {
        Self {
            columns,
            rows,
            colors: vec![None; columns * rows],
        }
    }

    /// A picture from text: each letter is the number of a colour, and
    /// anything else is empty.
    #[must_use]
    pub fn from_rows(rows: &[&str], palette: &[Color]) -> Self {
        let columns = rows.iter().map(|row| row.len()).max().unwrap_or(0);
        let mut pixels = Self::new(columns, rows.len());
        for (y, row) in rows.iter().enumerate() {
            for (x, letter) in row.chars().enumerate() {
                let number = letter
                    .to_digit(10)
                    .and_then(|digit| usize::try_from(digit).ok());
                let color = number.and_then(|number| palette.get(number));
                pixels.set(x, y, color.copied());
            }
        }
        pixels
    }

    #[must_use]
    pub fn get(&self, x: usize, y: usize) -> Option<Color> {
        let inside = x < self.columns && y < self.rows;
        inside.then(|| self.colors[y * self.columns + x]).flatten()
    }

    /// Nothing happens outside of the picture.
    pub fn set(&mut self, x: usize, y: usize, color: Option<Color>) {
        if x < self.columns && y < self.rows {
            self.colors[y * self.columns + x] = color;
        }
    }

    /// Gives the pixel, and all of its colour that it touches, a colour.
    pub fn fill(&mut self, x: usize, y: usize, color: Option<Color>) {
        let before = self.get(x, y);
        if before == color || x >= self.columns || y >= self.rows {
            return;
        }
        let mut open = vec![(x, y)];
        while let Some((x, y)) = open.pop() {
            if x >= self.columns || y >= self.rows || self.get(x, y) != before {
                continue;
            }
            self.set(x, y, color);
            open.extend([(x + 1, y), (x, y + 1)]);
            open.extend(x.checked_sub(1).map(|x| (x, y)));
            open.extend(y.checked_sub(1).map(|y| (x, y)));
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
enum Tool {
    #[default]
    Draw,
    Fill,
    Erase,
}

/// Drag to draw. With the keyboard, arrow keys move a mark and Space or Enter
/// uses the tool there.
#[derive(Clone)]
pub struct PixelCanvas {
    label: String,
    pixels: Signal<Pixels>,
    palette: Rc<[Color]>,
    size: f32,
}

#[derive(Clone)]
struct Local {
    tool: Signal<Tool>,
    color: Signal<usize>,
    /// Where the keyboard is, once it was used.
    mark: Signal<Option<(usize, usize)>>,
    /// Where the pointer was, while it draws.
    last: Signal<Option<(usize, usize)>>,
    focus: FocusNode,
}

impl PixelCanvas {
    #[must_use]
    pub fn new(label: impl Into<String>, pixels: Signal<Pixels>) -> Self {
        Self {
            label: label.into(),
            pixels,
            palette: Rc::new([
                hex(0x0018_181b),
                hex(0x00ef_4444),
                hex(0x00f5_9e0b),
                hex(0x0022_c55e),
                hex(0x003b_82f6),
                hex(0x00ec_4899),
            ]),
            size: 16.0,
        }
    }

    /// The colours to draw with.
    #[must_use]
    pub fn palette(mut self, palette: impl IntoIterator<Item = Color>) -> Self {
        self.palette = palette.into_iter().collect();
        self
    }

    /// How large a pixel is. Defaults to 16.
    #[must_use]
    pub const fn pixel_size(mut self, size: f32) -> Self {
        self.size = size;
        self
    }

    fn cell(&self, at: Offset) -> Option<(usize, usize)> {
        let (columns, rows) = {
            let pixels = self.pixels.get_untracked();
            (pixels.columns, pixels.rows)
        };
        let find = |count: usize, at: f32| {
            let mut all = 0..count;
            all.find(|index| {
                let start = position(*index) * self.size;
                (start..start + self.size).contains(&at)
            })
        };
        Some((find(columns, at.x)?, find(rows, at.y)?))
    }

    fn touch(&self, local: &Local, (x, y): (usize, usize)) {
        let color = self.palette.get(local.color.get_untracked()).copied();
        self.pixels
            .update(|pixels| match local.tool.get_untracked() {
                Tool::Draw => pixels.set(x, y, color),
                Tool::Erase => pixels.set(x, y, None),
                Tool::Fill => pixels.fill(x, y, color),
            });
    }

    /// Draws up to a cell from the last one, without gaps.
    fn drag(&self, local: &Local, to: (usize, usize)) {
        let from = local.last.get_untracked().unwrap_or(to);
        let steps = from.0.abs_diff(to.0).max(from.1.abs_diff(to.1)).max(1);
        let between = |from: usize, to: usize, step: usize| {
            (from * (steps - step) + to * step + steps / 2) / steps
        };
        for step in 0..=steps {
            let cell = (between(from.0, to.0, step), between(from.1, to.1, step));
            self.touch(local, cell);
        }
        local.last.set(Some(to));
    }

    fn canvas(&self, local: &Local) -> Widget {
        let pixels = self.pixels.get();
        let (columns, rows) = (pixels.columns, pixels.rows);
        let size = Size::new(position(columns) * self.size, position(rows) * self.size);
        let mark = local.mark.get();
        let filled = pixels.colors.iter().flatten().count();
        let mut value = format!("{filled} of {} pixels are drawn", columns * rows);
        if let Some((x, y)) = mark {
            value = format!("{value}. Column {}, row {}", x + 1, y + 1);
        }
        let area = Pressable::new(self.label.clone(), move |theme, _| {
            let drawn = Grid {
                pixels: pixels.clone(),
                mark,
                line: theme.border,
                ground: theme.card,
                ring: theme.ring,
            };
            SizedBox::new()
                .width(size.width)
                .height(size.height)
                .child(filling(drawn, draw))
                .into()
        });
        let (keys, own) = (self.clone(), local.clone());
        let area = area
            .radius(4.0)
            .focus_node(local.focus.clone())
            .semantics(move |semantics| semantics.role(SemanticRole::Image).value(value.clone()))
            .on_key(move |event| {
                let (x, y) = own.mark.get_untracked().unwrap_or((0, 0));
                let to = match event.code {
                    Code::ArrowLeft => (x.saturating_sub(1), y),
                    Code::ArrowRight => ((x + 1).min(columns.saturating_sub(1)), y),
                    Code::ArrowUp => (x, y.saturating_sub(1)),
                    Code::ArrowDown => (x, (y + 1).min(rows.saturating_sub(1))),
                    Code::Space | Code::Enter => {
                        keys.touch(&own, (x, y));
                        (x, y)
                    }
                    _ => return false,
                };
                own.mark.set(Some(to));
                true
            });
        let (down, moved) = (self.clone(), self.clone());
        let (press, drag, up, stop) = (local.clone(), local.clone(), local.clone(), local.clone());
        GestureDetector::new(area)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |event| {
                press.focus.request_focus();
                press.mark.set(None);
                press.last.set(None);
                if let Some(cell) = down.cell(event.local_position) {
                    down.drag(&press, cell);
                }
            })
            .on_pan_update(move |event| {
                let cell = moved.cell(event.local_position);
                if let Some(cell) = cell.filter(|cell| Some(*cell) != drag.last.get_untracked()) {
                    moved.drag(&drag, cell);
                }
            })
            .on_pan_end(move |_| {
                up.last.set(None);
            })
            .on_pan_cancel(move || {
                stop.last.set(None);
            })
            .into()
    }

    fn swatch(&self, local: &Local, index: usize) -> Widget {
        let (color, on) = (self.palette[index], local.color.get() == index);
        let choose = local.clone();
        Pressable::new(format!("Colour {}", index + 1), move |theme, _| {
            let edge = if on {
                theme.foreground
            } else {
                Color::TRANSPARENT
            };
            let dot = Container::new().width(18.0).height(18.0).decoration(
                BoxDecoration::new()
                    .color(color)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(9.0)),
            );
            Container::new()
                .padding(EdgeInsets::all(3.0))
                .decoration(
                    BoxDecoration::new()
                        .border(Border::new(2.0, edge))
                        .border_radius(BorderRadius::circular(14.0)),
                )
                .child(dot)
                .into()
        })
        .radius(14.0)
        .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(on))
        .on_press(move || {
            choose.color.set(index);
            if choose.tool.get_untracked() == Tool::Erase {
                choose.tool.set(Tool::Draw);
            }
        })
        .into()
    }

    fn build(&self, local: &Local) -> Widget {
        let tools = [
            ("Draw", Tool::Draw),
            ("Fill", Tool::Fill),
            ("Erase", Tool::Erase),
        ];
        let tools = tools.map(|(label, tool)| {
            let (choose, on) = (local.tool.clone(), local.tool.get() == tool);
            let variant = if on {
                ButtonVariant::Secondary
            } else {
                ButtonVariant::Ghost
            };
            let button = Button::new(label).variant(variant).size(ButtonSize::Small);
            Widget::from(button.on_press(move || {
                choose.set(tool);
            }))
        });
        let pixels = self.pixels.clone();
        let clear = Button::new("Clear")
            .variant(ButtonVariant::Ghost)
            .size(ButtonSize::Small)
            .on_press(move || {
                pixels.update(|pixels| *pixels = Pixels::new(pixels.columns, pixels.rows));
            });
        let tools = Row::new(tools.into_iter().chain(std::iter::once(clear.into())))
            .main_axis_size(MainAxisSize::Min)
            .spacing(2.0);
        let colors = (0..self.palette.len()).map(|index| self.swatch(local, index));
        let colors = Wrap::new(colors).spacing(2.0);
        let colors = Semantics::new(colors)
            .role(SemanticRole::RadioGroup)
            .label("Colour");
        Column::new([self.canvas(local), colors.into(), tools.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(10.0)
            .into()
    }
}

#[derive(PartialEq)]
struct Grid {
    pixels: Pixels,
    mark: Option<(usize, usize)>,
    line: Color,
    ground: Color,
    ring: Color,
}

fn draw(grid: &Grid, canvas: &mut Canvas, size: Size) {
    let pixels = &grid.pixels;
    let wide = size.width / position(pixels.columns).max(1.0);
    let paint = |color| Paint::new().color(color);
    let cell = |x: usize, y: usize, inset: f32| {
        Rect::from_origin_size(
            Offset::new(
                position(x).mul_add(wide, inset),
                position(y).mul_add(wide, inset),
            ),
            Size::new(inset.mul_add(-2.0, wide), inset.mul_add(-2.0, wide)),
        )
    };
    canvas.draw_rect(
        Rect::from_origin_size(Offset::ZERO, size),
        &paint(grid.line),
    );
    for y in 0..pixels.rows {
        for x in 0..pixels.columns {
            let color = pixels.get(x, y);
            let inset = if color.is_some() { 0.0 } else { 0.5 };
            canvas.draw_rect(cell(x, y, inset), &paint(color.unwrap_or(grid.ground)));
        }
    }
    if let Some((x, y)) = grid.mark {
        let ring = stroke(grid.ring, 2.0);
        canvas.draw_rect(cell(x, y, 1.0), &ring);
    }
}

impl From<PixelCanvas> for Widget {
    fn from(value: PixelCanvas) -> Self {
        let local = || Local {
            tool: Signal::new(Tool::default()),
            color: Signal::new(0),
            mark: Signal::new(None),
            last: Signal::new(None),
            focus: FocusNode::new(),
        };
        Self::with_mounted_value(local, move |local, _| value.build(local))
    }
}

// Adapted from SmoothUI, <https://github.com/educlopez/smoothui>, under the MIT License:
//
// Copyright (c) 2024 Eduardo Calvo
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
