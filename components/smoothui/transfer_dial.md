# Transfer dial

A download on a dial: how far it is, how fast, and a button to stop it.

```sh
cargo incular add smoothui/transfer_dial
```

- Works with incular 0.1.6
- Also adds: drawing, icon, marks, motion, pressable, theme

## Usage

```rust
use crate::ui::{
    smoothui::transfer_dial::{Transfer, TransferDial},
    timer,
};
use incular::prelude::*;
use std::time::Duration;

fn download(first: Transfer) -> Widget {
    Widget::with_mounted_value(
        move || {
            let running = matches!(first, Transfer::Running(_));
            (Signal::new(first), Signal::new(running))
        },
        |(transfer, running), _| {
            let (state, run) = (transfer.clone(), running.clone());
            let press = move || {
                let start = state.get_untracked() == Transfer::Waiting;
                run.set(start);
                state.set(if start {
                    Transfer::Running(0.0)
                } else {
                    Transfer::Waiting
                });
            };
            let detail = match transfer.get() {
                Transfer::Waiting => "184 MB".to_owned(),
                Transfer::Running(share) => format!("{:.0} of 184 MB", share * 184.0),
                Transfer::Done => "Saved".to_owned(),
            };
            let dial = TransferDial::new("the film", transfer.get(), press).detail(detail);
            let (state, stop) = (transfer.clone(), running.clone());
            timer::every(
                Duration::from_millis(200),
                running.clone(),
                move || {
                    if let Transfer::Running(share) = state.get_untracked() {
                        let share = share + 0.025;
                        if share >= 1.0 {
                            stop.set(false);
                            state.set(Transfer::Done);
                        } else {
                            state.set(Transfer::Running(share));
                        }
                    }
                },
                dial,
            )
        },
    )
}

pub fn preview() -> Widget {
    download(Transfer::Running(0.4))
}
```

## Examples

### Before the start

```rust
use crate::ui::{
    smoothui::transfer_dial::{Transfer, TransferDial},
    timer,
};
use incular::prelude::*;
use std::time::Duration;

fn download(first: Transfer) -> Widget {
    Widget::with_mounted_value(
        move || {
            let running = matches!(first, Transfer::Running(_));
            (Signal::new(first), Signal::new(running))
        },
        |(transfer, running), _| {
            let (state, run) = (transfer.clone(), running.clone());
            let press = move || {
                let start = state.get_untracked() == Transfer::Waiting;
                run.set(start);
                state.set(if start {
                    Transfer::Running(0.0)
                } else {
                    Transfer::Waiting
                });
            };
            let detail = match transfer.get() {
                Transfer::Waiting => "184 MB".to_owned(),
                Transfer::Running(share) => format!("{:.0} of 184 MB", share * 184.0),
                Transfer::Done => "Saved".to_owned(),
            };
            let dial = TransferDial::new("the film", transfer.get(), press).detail(detail);
            let (state, stop) = (transfer.clone(), running.clone());
            timer::every(
                Duration::from_millis(200),
                running.clone(),
                move || {
                    if let Transfer::Running(share) = state.get_untracked() {
                        let share = share + 0.025;
                        if share >= 1.0 {
                            stop.set(false);
                            state.set(Transfer::Done);
                        } else {
                            state.set(Transfer::Running(share));
                        }
                    }
                },
                dial,
            )
        },
    )
}

pub fn waiting() -> Widget {
    download(Transfer::Waiting)
}
```

### When it is here

```rust
use crate::ui::{
    smoothui::transfer_dial::{Transfer, TransferDial},
    timer,
};
use incular::prelude::*;
use std::time::Duration;

fn download(first: Transfer) -> Widget {
    Widget::with_mounted_value(
        move || {
            let running = matches!(first, Transfer::Running(_));
            (Signal::new(first), Signal::new(running))
        },
        |(transfer, running), _| {
            let (state, run) = (transfer.clone(), running.clone());
            let press = move || {
                let start = state.get_untracked() == Transfer::Waiting;
                run.set(start);
                state.set(if start {
                    Transfer::Running(0.0)
                } else {
                    Transfer::Waiting
                });
            };
            let detail = match transfer.get() {
                Transfer::Waiting => "184 MB".to_owned(),
                Transfer::Running(share) => format!("{:.0} of 184 MB", share * 184.0),
                Transfer::Done => "Saved".to_owned(),
            };
            let dial = TransferDial::new("the film", transfer.get(), press).detail(detail);
            let (state, stop) = (transfer.clone(), running.clone());
            timer::every(
                Duration::from_millis(200),
                running.clone(),
                move || {
                    if let Transfer::Running(share) = state.get_untracked() {
                        let share = share + 0.025;
                        if share >= 1.0 {
                            stop.set(false);
                            state.set(Transfer::Done);
                        } else {
                            state.set(Transfer::Running(share));
                        }
                    }
                },
                dial,
            )
        },
    )
}

pub fn done() -> Widget {
    download(Transfer::Done)
}
```

## ui/smoothui/transfer_dial.rs

```rust
//! A download on a dial: how far it is, how fast, and a button to stop it.

use super::super::{
    drawing::{center, filling, square, stroke},
    icon::{Glyph, icon},
    marks::{Mark, mark},
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{prelude::*, rendering::FillRule, widgets::ExcludeSemantics};
use std::{f32::consts::TAU, rc::Rc, sync::Arc, time::Duration};

/// How far a download is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Transfer {
    #[default]
    Waiting,
    /// The share that is here, from 0 to 1.
    Running(f32),
    Done,
}

/// `on_press` starts what waits, and stops what runs.
#[derive(Clone)]
pub struct TransferDial {
    label: String,
    detail: String,
    transfer: Transfer,
    on_press: Rc<dyn Fn()>,
}

impl TransferDial {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        transfer: Transfer,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            detail: String::new(),
            transfer,
            on_press: Rc::new(on_press),
        }
    }

    /// Such as the speed or the time that is left.
    #[must_use]
    pub fn detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = detail.into();
        self
    }
}

#[derive(PartialEq)]
struct Dial {
    share: f32,
    mark: Color,
    track: Color,
    tick: Color,
}

fn draw(dial: &Dial, canvas: &mut Canvas, size: Size) {
    const TICKS: u8 = 60;
    let middle = center(size);
    let radius = size.width / 2.0;
    let place = |angle: f32, far: f32| {
        Offset::new(
            angle.sin().mul_add(far, middle.x),
            angle.cos().mul_add(-far, middle.y),
        )
    };
    for tick in 0..TICKS {
        let part = f32::from(tick) / f32::from(TICKS);
        let long = if tick % 5 == 0 { 8.0 } else { 4.0 };
        let past = part < dial.share;
        let line = stroke(if past { dial.mark } else { dial.tick }, 1.5);
        let angle = part * TAU;
        canvas.draw_line(
            place(angle, radius - 1.0),
            place(angle, radius - 1.0 - long),
            &line,
        );
    }
    let ring = square(middle, radius - 18.0);
    let line = |color| stroke(color, 7.0);
    canvas.draw_circle(middle, radius - 18.0, &line(dial.track));
    if dial.share > 0.0 {
        let mut path = Path::builder();
        path.arc_to(ring, -TAU / 4.0, dial.share.min(0.9999) * TAU, true);
        canvas.draw_path(Arc::new(path.build()), &line(dial.mark), FillRule::NonZero);
    }
}

impl From<TransferDial> for Widget {
    fn from(value: TransferDial) -> Self {
        const SIZE: f32 = 184.0;
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let share = match value.transfer {
                Transfer::Waiting => 0.0,
                Transfer::Running(share) => share.clamp(0.0, 1.0),
                Transfer::Done => 1.0,
            };
            let done = value.transfer == Transfer::Done;
            let running = matches!(value.transfer, Transfer::Running(_));
            let colors = (
                if done {
                    hex(0x0016_a34a)
                } else {
                    theme.primary
                },
                theme.muted,
                theme.input,
            );
            let dial = glide(share, share, Duration::from_millis(250), move |share| {
                let (mark, track, tick) = colors;
                let dial = Dial {
                    share,
                    mark,
                    track,
                    tick,
                };
                filling(dial, draw)
            });
            let percent = format!("{:.0} %", share * 100.0);
            let shown = if done {
                icon(Glyph::Check, 36.0, hex(0x0016_a34a))
            } else if running {
                let style = Theme::title(theme.foreground).font_size(30.0);
                Text::new(percent.clone()).style(style).into()
            } else {
                mark(Mark::ArrowDown, 34.0, theme.foreground)
            };
            let detail = Text::new(value.detail.clone())
                .style(Theme::small(theme.muted_foreground))
                .align(TextAlign::Center);
            let middle = Column::new([shown, detail.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(6.0);
            let layers = [
                Self::from(Positioned::fill(dial)),
                Positioned::fill(Center::new(middle)).into(),
            ];
            let dial = SizedBox::new()
                .width(SIZE)
                .height(SIZE)
                .child(Stack::new(layers));
            let dial = Self::from(ExcludeSemantics::new(dial));
            let label = match value.transfer {
                Transfer::Waiting => format!("Download {}", value.label),
                Transfer::Running(_) => format!("Stop the download of {}", value.label),
                Transfer::Done => format!("{} is here", value.label),
            };
            let (press, detail) = (value.on_press.clone(), value.detail.clone());
            Pressable::new(label, move |_, _| dial.clone())
                .radius(SIZE / 2.0)
                .enabled(!done)
                .semantics(move |semantics| {
                    let semantics = semantics.description(detail.clone());
                    if running {
                        semantics.value(percent.clone())
                    } else {
                        semantics
                    }
                })
                .on_press(move || press())
                .into()
        })
        .into()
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
