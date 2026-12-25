# Signature pad

A place to sign with a pen, a finger or the pointer.

```sh
cargo incular add kokonutui/signature_pad
```

- Works with incular 0.1.6
- Also adds: button, drawing, theme

## Usage

```rust
use crate::ui::kokonutui::signature_pad::SignaturePad;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(|| Signal::new(Vec::new()), |strokes, _| pad(strokes))
}

fn pad(strokes: &Signal<Vec<Vec<Offset>>>) -> Widget {
    SizedBox::new()
        .width(360.0)
        .child(SignaturePad::new("Your signature", strokes.clone()))
        .into()
}
```

## Examples

### Signed

```rust
use crate::ui::kokonutui::signature_pad::SignaturePad;
use incular::prelude::*;

pub fn signed() -> Widget {
    Widget::with_mounted_value(
        || {
            let wave = [
                (60.0, 90.0),
                (80.0, 40.0),
                (95.0, 60.0),
                (85.0, 110.0),
                (110.0, 85.0),
                (130.0, 70.0),
                (135.0, 100.0),
                (160.0, 80.0),
                (180.0, 100.0),
                (210.0, 75.0),
                (260.0, 85.0),
            ];
            Signal::new(vec![wave.map(|(x, y)| Offset::new(x, y)).to_vec()])
        },
        |strokes, _| pad(strokes),
    )
}

fn pad(strokes: &Signal<Vec<Vec<Offset>>>) -> Widget {
    SizedBox::new()
        .width(360.0)
        .child(SignaturePad::new("Your signature", strokes.clone()))
        .into()
}
```

## ui/kokonutui/signature_pad.rs

```rust
//! A place to sign with a pen, a finger or the pointer.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::{filling, stroke},
    theme::Theme,
};
use incular::{
    prelude::*,
    rendering::FillRule,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{rc::Rc, sync::Arc};

/// The lines of a signature, each from where the pen came down to where it
/// left.
pub type Strokes = Vec<Vec<Offset>>;

/// Not everyone can draw: offer to type the name as well.
#[derive(Clone)]
pub struct SignaturePad {
    label: String,
    strokes: Signal<Strokes>,
    height: f32,
}

impl SignaturePad {
    /// `label` is the accessible name. The pad is as wide as its parent.
    #[must_use]
    pub fn new(label: impl Into<String>, strokes: Signal<Strokes>) -> Self {
        Self {
            label: label.into(),
            strokes,
            height: 160.0,
        }
    }

    /// Defaults to 160.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn pad(&self, theme: &Theme) -> Widget {
        let strokes = self.strokes.get();
        let signed = !strokes.is_empty();
        let drawn = Drawn {
            strokes: strokes.into(),
            ink: theme.foreground,
            line: theme.input,
        };
        let hint = Text::new("Sign here").style(Theme::text(theme.muted_foreground));
        let hint = Opacity::new(if signed { 0.0 } else { 1.0 }, Center::new(hint));
        let field = Container::new()
            .height(self.height)
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(ClipRRect::new(
                theme.radius,
                Stack::new([
                    Positioned::fill(hint),
                    Positioned::fill(filling(drawn, draw)),
                ]),
            ));
        let (start, go) = (self.strokes.clone(), self.strokes.clone());
        let field = GestureDetector::new(field)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_pan_down(move |event| {
                start.update(|strokes| strokes.push(vec![event.local_position]));
            })
            .on_pan_update(move |event| {
                go.update(|strokes| {
                    if let Some(line) = strokes.last_mut() {
                        line.push(event.local_position);
                    }
                });
            });
        Semantics::new(ExcludeSemantics::new(
            MouseRegion::new(field).cursor(MouseCursor::Crosshair),
        ))
        .role(SemanticRole::Image)
        .label(self.label.clone())
        .value(if signed { "Signed" } else { "Not signed" })
        .container(true)
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let signed = !self.strokes.get().is_empty();
        let (undo, clear) = (self.strokes.clone(), self.strokes.clone());
        let button = |label: &str| {
            Button::new(label)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .enabled(signed)
        };
        let buttons = Row::new([
            button("Undo").on_press(move || {
                undo.update(|strokes| {
                    strokes.pop();
                });
            }),
            button("Clear").on_press(move || {
                clear.set(Strokes::new());
            }),
        ])
        .main_axis_alignment(MainAxisAlignment::End)
        .spacing(4.0);
        Column::new([self.pad(theme), buttons.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0)
            .into()
    }
}

#[derive(PartialEq)]
struct Drawn {
    strokes: Rc<[Vec<Offset>]>,
    ink: Color,
    line: Color,
}

/// The line that goes smoothly through the middles between `points`.
#[must_use]
pub fn smooth(points: &[Offset]) -> Path {
    let mut path = Path::builder();
    if let Some(first) = points.first() {
        path.move_to(*first);
        // A dot, should there be nothing more.
        path.line_to(Offset::new(first.x + 0.1, first.y));
    }
    for pair in points.windows(2) {
        path.quadratic_to(pair[0], pair[0].lerp(&pair[1], 0.5));
    }
    if let Some(last) = points.last() {
        path.line_to(*last);
    }
    path.build()
}

fn draw(drawn: &Drawn, canvas: &mut Canvas, size: Size) {
    let y = size.height - 32.0;
    let ends = [Offset::new(24.0, y), Offset::new(size.width - 24.0, y)];
    canvas.draw_line(ends[0], ends[1], &stroke(drawn.line, 1.0));
    let ink = stroke(drawn.ink, 2.5);
    for line in drawn.strokes.iter() {
        canvas.draw_path(Arc::new(smooth(line)), &ink, FillRule::NonZero);
    }
}

impl From<SignaturePad> for Widget {
    fn from(value: SignaturePad) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
