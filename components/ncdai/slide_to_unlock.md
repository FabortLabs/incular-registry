# Slide to unlock

A handle that is dragged all the way along to do something.

```sh
cargo incular add ncdai/slide_to_unlock
```

- Works with incular 0.1.6
- Also adds: letters, marks, motion, pressable, theme

## Usage

```rust
use crate::ui::{ncdai::slide_to_unlock::SlideToUnlock, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0_u32),
        |times, context| {
            let more = times.clone();
            let slide = SlideToUnlock::new("Slide to unlock", move || {
                more.update(|times| *times += 1);
            });
            let color = Theme::of(context).muted_foreground;
            let count = Text::new(format!("Unlocked {} times", times.get()));
            Column::new([
                Widget::from(SizedBox::new().width(260.0).child(slide)),
                count.style(Theme::small(color)).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0)
            .into()
        },
    )
}
```

## ui/ncdai/slide_to_unlock.rs

```rust
//! A handle that is dragged all the way along to do something.

use super::super::{
    letters::shimmer,
    marks::{Mark, mark},
    motion::glide,
    pressable::Pressable,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{rc::Rc, time::Duration};

/// Enter does it too, for those who use the keyboard.
#[derive(Clone)]
pub struct SlideToUnlock {
    label: String,
    on_unlock: Rc<dyn Fn()>,
}

const HANDLE: f32 = 64.0;
const HIGH: f32 = 44.0;

impl SlideToUnlock {
    #[must_use]
    pub fn new(label: impl Into<String>, on_unlock: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            on_unlock: Rc::new(on_unlock),
        }
    }

    fn build(&self, slide: &Slide, theme: &Theme) -> Widget {
        let (value, slide, theme) = (self.clone(), slide.clone(), *theme);
        let track = LayoutBuilder::new(move |_, room| {
            let most = (room.max_width() - HANDLE).max(1.0);
            let (at, held) = (slide.at.get(), slide.held.get());
            let time = Duration::from_millis(if held { 1 } else { 250 });
            let gone = (1.0 - at / HANDLE).clamp(0.0, 1.0);
            let text = shimmer(
                &value.label,
                &Theme::label(theme.muted_foreground),
                theme.foreground,
                Duration::from_secs(3),
            );
            let text = Opacity::new(gone, ExcludeSemantics::new(text));
            let text = Padding::new(EdgeInsets::only(HANDLE, 0.0, 8.0, 0.0), Center::new(text));
            let handle = value.handle(&slide, most);
            let handle = glide(at, at, time, move |at: f32| {
                // The handle is pressed where it is seen.
                let handle = Padding::new(EdgeInsets::only(at, 0.0, 0.0, 0.0), handle.clone());
                Align::new(Alignment::CENTER_LEFT, handle).into()
            });
            Stack::new([Positioned::fill(text), Positioned::fill(handle)]).into()
        });
        Container::new()
            .height(HIGH + 8.0)
            .padding(EdgeInsets::all(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
            .child(track)
            .into()
    }

    fn handle(&self, slide: &Slide, most: f32) -> Widget {
        let (unlock, tapped) = (self.on_unlock.clone(), self.on_unlock.clone());
        let handle = Pressable::new(self.label.clone(), |theme, _| {
            Container::new()
                .width(HANDLE)
                .height(HIGH)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.primary)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(mark(Mark::ArrowRight, 20.0, theme.primary_foreground))
                .into()
        })
        // A click with the mouse is not enough: it has to be dragged.
        .on_key(move |event| {
            let used = matches!(event.code, Code::Enter | Code::Space);
            if used && !event.repeat {
                unlock();
            }
            used
        })
        .semantics(move |semantics| {
            let tapped = tapped.clone();
            semantics.on_tap(move || tapped())
        });
        let (grab, moved, let_go, lost) =
            (slide.clone(), slide.clone(), slide.clone(), slide.clone());
        let unlock = self.on_unlock.clone();
        GestureDetector::new(handle)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_start(move |_| {
                grab.held.set(true);
            })
            .on_horizontal_drag_update(move |event| {
                let at = moved.at.get_untracked() + event.delta.x;
                moved.at.set(at.clamp(0.0, most));
            })
            .on_horizontal_drag_end(move |_| {
                let there = let_go.at.get_untracked() >= most - 1.0;
                let_go.back();
                if there {
                    unlock();
                }
            })
            .on_horizontal_drag_cancel(move || lost.back())
            .into()
    }
}

#[derive(Clone)]
struct Slide {
    at: Signal<f32>,
    held: Signal<bool>,
}

impl Slide {
    fn back(&self) {
        self.held.set(false);
        self.at.set(0.0);
    }
}

impl From<SlideToUnlock> for Widget {
    fn from(value: SlideToUnlock) -> Self {
        Self::with_mounted_value(
            || Slide {
                at: Signal::new(0.0),
                held: Signal::new(false),
            },
            move |slide, context| value.build(slide, &Theme::of(context)),
        )
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
