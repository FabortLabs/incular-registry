# Contact sheet

Strips of film to choose the best frames from, with a red pencil.

```sh
cargo incular add kokonutui/contact_sheet
```

- Works with incular 0.1.6
- Also adds: button, drawing, pressable, theme

## Usage

```rust
use crate::ui::{kokonutui::contact_sheet::ContactSheet, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};
use std::collections::BTreeSet;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(BTreeSet::from([1, 6])),
        |picked, _| {
            let frames = (0..8_u8).map(|index| {
                let tone = 0x30 + index * 0x14;
                let from = Offset::new(0.0, f32::from(index % 3) * 20.0);
                let light = tone.saturating_add(0x50);
                let light = Color::rgba(light, light, light, 255);
                let dark = GradientStops::even(&[light, hex(0x0026_2626)]);
                let picture = Container::new()
                    .background(LinearGradient::new(from, Offset::new(90.0, 62.0), dark))
                    .child(SizedBox::expand());
                (format!("Frame {}", index + 1), picture)
            });
            let sheet = ContactSheet::new("Roll 14", frames, picked.clone(), |_| {});
            SizedBox::new().width(420.0).child(sheet).into()
        },
    )
}
```

## ui/kokonutui/contact_sheet.rs

```rust
//! Strips of film to choose the best frames from, with a red pencil.

use super::super::{
    button::{Button, ButtonSize},
    drawing::{over, scatter, stroke},
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{prelude::*, rendering::FillRule};
use std::{collections::BTreeSet, f32::consts::TAU, rc::Rc, sync::Arc};

type OnDone = Rc<dyn Fn(&BTreeSet<usize>)>;

/// A press circles a frame, as on a sheet of prints.
#[derive(Clone)]
pub struct ContactSheet {
    title: String,
    frames: Rc<[(String, Widget)]>,
    picked: Signal<BTreeSet<usize>>,
    strip: usize,
    on_done: OnDone,
}

impl ContactSheet {
    /// `frames` are what is on each with its picture, which fills it.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        frames: impl IntoIterator<Item = (impl Into<String>, impl Into<Widget>)>,
        picked: Signal<BTreeSet<usize>>,
        on_done: impl Fn(&BTreeSet<usize>) + 'static,
    ) -> Self {
        let frames = frames.into_iter();
        Self {
            title: title.into(),
            frames: frames
                .map(|(name, picture)| (name.into(), picture.into()))
                .collect(),
            picked,
            strip: 4,
            on_done: Rc::new(on_done),
        }
    }

    /// How many frames are on a strip. Defaults to 4.
    #[must_use]
    pub const fn strip(mut self, frames: usize) -> Self {
        self.strip = frames;
        self
    }

    fn frame(&self, index: usize) -> Widget {
        let (name, picture) = self.frames[index].clone();
        let on = self.picked.get().contains(&index);
        let picked = self.picked.clone();
        let frame = Pressable::new(name, move |_, state| {
            let light = if state.hovered { 0.82 } else { 1.0 };
            let picture = SizedBox::new()
                .height(62.0)
                .child(Opacity::new(light, picture.clone()));
            let mark = Mark {
                on,
                seed: u16::try_from(index).unwrap_or(0) * 7,
            };
            over(picture, mark, draw)
        })
        .radius(2.0)
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(move || {
            picked.update(|picked| {
                if !picked.remove(&index) {
                    picked.insert(index);
                }
            });
        });
        let number = Text::new(format!("{}A", index + 1))
            .style(Theme::small(hex(0x00fb_bf24)).font_size(10.0));
        Column::new([Widget::from(frame), number.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(3.0)
            .into()
    }

    /// A row of holes along the film.
    fn holes(&self) -> Widget {
        let holes = (0..self.strip * 6).map(|_| {
            Container::new().width(7.0).height(5.0).decoration(
                BoxDecoration::new()
                    .color(hex(0x00e5_e5e5))
                    .border_radius(BorderRadius::circular(1.5)),
            )
        });
        Row::new(holes)
            .main_axis_alignment(MainAxisAlignment::SpaceBetween)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let all: Vec<usize> = (0..self.frames.len()).collect();
        let strips = all.chunks(self.strip.max(1)).map(|strip| {
            let frames = strip.iter().map(|index| self.frame(*index));
            // The last strip may be short.
            let empty = (strip.len()..self.strip).map(|_| SizedBox::shrink().into());
            let frames = frames.chain(empty).map(Expanded::new);
            let film = Column::new([
                self.holes(),
                Row::new(frames)
                    .spacing(6.0)
                    .cross_axis_alignment(CrossAxisAlignment::Start)
                    .into(),
                self.holes(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0);
            Container::new()
                .padding(EdgeInsets::symmetric(8.0, 6.0))
                .color(hex(0x0017_1717))
                .child(film)
        });
        let strips = Column::new(strips)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let picked = self.picked.get();
        let said = format!("{} of {} picked", picked.len(), self.frames.len());
        let words = Column::new([
            Text::new(self.title.clone()).style(Theme::label(theme.foreground)),
            Text::new(said).style(Theme::small(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
        let done = self.on_done.clone();
        let export = Button::new("Use them")
            .size(ButtonSize::Small)
            .enabled(!picked.is_empty())
            .on_press(move || done(&picked));
        let head = Row::new([Widget::from(Expanded::new(words)), export.into()]);
        Column::new([Widget::from(head), strips.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    }
}

#[derive(PartialEq)]
struct Mark {
    on: bool,
    seed: u16,
}

/// A circle drawn by hand, which goes round a little more than once.
fn draw(mark: &Mark, canvas: &mut Canvas, size: Size) {
    if !mark.on {
        return;
    }
    let point = |step: u16| {
        let turn = (f32::from(step) / 24.0).mul_add(TAU, -2.0);
        let grown = f32::from(step).mul_add(0.004, 0.84);
        let shake = (scatter(mark.seed + step / 6) - 0.5) * 0.1;
        Offset::new(
            turn.cos().mul_add(f32::midpoint(grown, shake), 0.5) * size.width,
            turn.sin().mul_add(f32::midpoint(grown, -shake), 0.5) * size.height,
        )
    };
    let mut path = Path::builder();
    path.move_to(point(0));
    for step in 1..=27 {
        path.line_to(point(step));
    }
    let pencil = stroke(hex(0x00ef_4444), 3.0);
    canvas.draw_path(Arc::new(path.build()), &pencil, FillRule::NonZero);
}

impl From<ContactSheet> for Widget {
    fn from(value: ContactSheet) -> Self {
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
