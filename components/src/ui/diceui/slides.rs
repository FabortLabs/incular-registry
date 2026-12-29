//! What is on the slides of a presentation, and how it is moved.

use super::super::drawing::filling;
use incular::{painting::CornerRadii, prelude::*};

/// The size that all places on a slide refer to.
pub const PAGE: Size = Size {
    width: 960.0,
    height: 540.0,
};
/// Nothing gets smaller than this.
const LEAST: f32 = 24.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Look {
    Text {
        text: String,
        size: f32,
        bold: bool,
        color: Color,
    },
    /// A box with corners of a `radius`.
    Box {
        color: Color,
        radius: f32,
    },
    Oval {
        color: Color,
    },
}

/// One thing on a slide.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub look: Look,
    pub at: Offset,
    pub size: Size,
}

impl Item {
    #[must_use]
    pub const fn new(look: Look, [x, y, width, height]: [f32; 4]) -> Self {
        Self {
            look,
            at: Offset::new(x, y),
            size: Size { width, height },
        }
    }

    #[must_use]
    pub fn text(text: impl Into<String>, size: f32, color: Color, place: [f32; 4]) -> Self {
        let look = Look::Text {
            text: text.into(),
            size,
            bold: false,
            color,
        };
        Self::new(look, place)
    }

    /// Makes a text bold. Shapes stay as they are.
    #[must_use]
    pub fn bold(mut self) -> Self {
        if let Look::Text { bold, .. } = &mut self.look {
            *bold = true;
        }
        self
    }

    /// What it is, for assistive technology.
    #[must_use]
    pub fn name(&self) -> String {
        match &self.look {
            Look::Text { text, .. } => text.clone(),
            Look::Box { .. } => "Box".to_owned(),
            Look::Oval { .. } => "Oval".to_owned(),
        }
    }

    /// Its look on a slide that is `scale` times its size.
    #[must_use]
    pub fn view(&self, scale: f32) -> Widget {
        match &self.look {
            Look::Text {
                text,
                size,
                bold,
                color,
            } => {
                let weight = if *bold {
                    FontWeight::BOLD
                } else {
                    FontWeight::NORMAL
                };
                let style = TextStyle::new()
                    .font_size(size * scale)
                    .font_weight(weight)
                    .color(*color);
                Text::new(text.clone()).style(style).into()
            }
            Look::Box { color, radius } => {
                filling((*color, radius * scale), |(color, radius), canvas, size| {
                    let all = Rect::from_origin_size(Offset::ZERO, size);
                    let all = RRect::new(all, CornerRadii::uniform(*radius));
                    canvas.draw_rrect(all, &Paint::new().color(*color));
                })
            }
            Look::Oval { color } => filling(*color, |color, canvas, size| {
                let all = Rect::from_origin_size(Offset::ZERO, size);
                canvas.draw_oval(all, &Paint::new().color(*color));
            }),
        }
    }

    /// Makes it larger or smaller by its lower right corner.
    pub fn resize(&mut self, by: Offset) {
        let longer = |length: f32, by: f32, at: f32, room: f32| {
            (length + by).clamp(LEAST, (room - at).max(LEAST))
        };
        self.size = Size::new(
            longer(self.size.width, by.x, self.at.x, PAGE.width),
            longer(self.size.height, by.y, self.at.y, PAGE.height),
        );
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slide {
    pub color: Color,
    pub items: Vec<Item>,
}

impl Slide {
    #[must_use]
    pub fn new(color: Color, items: impl IntoIterator<Item = Item>) -> Self {
        Self {
            color,
            items: items.into_iter().collect(),
        }
    }

    /// The whole slide, `width` wide, to look at only.
    #[must_use]
    pub fn view(&self, width: f32) -> Widget {
        let scale = width / PAGE.width;
        let items = self.items.iter().map(|item| {
            Positioned::new(item.view(scale))
                .left(item.at.x * scale)
                .top(item.at.y * scale)
                .width(item.size.width * scale)
                .height(item.size.height * scale)
        });
        let items = items.map(Widget::from);
        let back = Positioned::fill(Container::new().color(self.color)).into();
        SizedBox::new()
            .width(width)
            .height(PAGE.height * scale)
            .child(ClipRect::new(Stack::new(
                std::iter::once(back).chain(items),
            )))
            .into()
    }
}

/// Where something of a `size` goes that is dragged to `at`: onto a line of
/// the page or of the `others` when it is near one. Those lines come second,
/// each with whether it stands upright.
#[must_use]
pub fn snap<'a>(
    at: Offset,
    size: Size,
    others: impl IntoIterator<Item = &'a Item>,
) -> (Offset, Vec<(bool, f32)>) {
    let mut upright = vec![0.0, PAGE.width / 2.0, PAGE.width];
    let mut level = vec![0.0, PAGE.height / 2.0, PAGE.height];
    for other in others {
        let ends = |at: f32, length: f32| [at, length.mul_add(0.5, at), at + length];
        upright.extend(ends(other.at.x, other.size.width));
        level.extend(ends(other.at.y, other.size.height));
    }
    let (x, first) = onto(at.x, size.width, &upright);
    let (y, second) = onto(at.y, size.height, &level);
    let lines = first.map(|line| (true, line)).into_iter();
    let lines = lines.chain(second.map(|line| (false, line))).collect();
    (Offset::new(x, y), lines)
}

fn onto(at: f32, length: f32, lines: &[f32]) -> (f32, Option<f32>) {
    /// So near, it is drawn to the line.
    const NEAR: f32 = 8.0;
    let parts = [0.0, length / 2.0, length];
    let ways = parts.into_iter().flat_map(|part| {
        let way = move |line: &f32| (line - part - at, *line);
        lines.iter().map(way)
    });
    let nearest = ways.min_by(|one, two| one.0.abs().total_cmp(&two.0.abs()));
    match nearest {
        Some((way, line)) if way.abs() <= NEAR => (at + way, Some(line)),
        _ => (at, None),
    }
}

// Adapted from Dice UI, <https://github.com/sadmann7/diceui>, under the MIT License:
//
// Copyright (c) 2024 Sadman Sakib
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
