# Reel

Pictures that follow each other by themselves, with bars that say how far they are.

```sh
cargo incular add kibo/reel
```

- Works with incular 0.1.6
- Also adds: icon, letters, pressable, timer

## Usage

```rust
use crate::ui::{kibo::reel::Reel, theme::hex};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let scenes = [
        ("The sea in the morning", 0x0e_a5_e9, 0xfd_e6_8a),
        ("A forest at noon", 0x16_a3_4a, 0x14_53_2d),
        ("The city at night", 0x1e_1b_4b, 0xdb_27_77),
    ];
    let pages = scenes.map(|(words, from, to)| {
        let picture = LinearGradient::new(
            Offset::ZERO,
            Offset::new(0.0, 420.0),
            GradientStops::even(&[hex(from), hex(to)]),
        );
        (
            words.to_owned(),
            Container::new().background(picture).into(),
        )
    });
    let at = Signal::new(0);
    let again = at.clone();
    Reel::new("A day out", pages, at)
        .size(236.0, 420.0)
        .on_end(move || {
            again.set(0);
        })
        .into()
}
```

## ui/kibo/reel.rs

```rust
//! Pictures that follow each other by themselves, with bars that say how far
//! they are.

use super::super::{
    icon::{Glyph, icon},
    letters::position,
    pressable::Pressable,
    timer::every,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{rc::Rc, time::Duration};

/// Press the right half to go on and the left one to go back. The keyboard has
/// Left, Right and Space.
#[derive(Clone)]
pub struct Reel {
    label: String,
    pages: Rc<[(String, Widget)]>,
    at: Signal<usize>,
    each: Duration,
    size: Size,
    on_end: Option<Rc<dyn Fn()>>,
}

#[derive(Clone)]
struct Local {
    playing: Signal<bool>,
    /// How many hundredths of the time of a page are over.
    done: Signal<u8>,
}

impl Reel {
    /// `pages` are what each picture shows, in words, and the picture. `at` is
    /// the number of the one shown, counted from 0.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        pages: impl IntoIterator<Item = (String, Widget)>,
        at: Signal<usize>,
    ) -> Self {
        Self {
            label: label.into(),
            pages: pages.into_iter().collect(),
            at,
            each: Duration::from_secs(5),
            size: Size::new(270.0, 480.0),
            on_end: None,
        }
    }

    /// How long each picture is shown.
    #[must_use]
    pub fn each(mut self, duration: Duration) -> Self {
        self.each = duration;
        self
    }

    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Self {
        self.size = Size::new(width, height);
        self
    }

    /// Called after the last picture.
    #[must_use]
    pub fn on_end(mut self, callback: impl Fn() + 'static) -> Self {
        self.on_end = Some(Rc::new(callback));
        self
    }

    fn go(&self, local: &Local, forward: bool) {
        let at = self.at.get_untracked();
        if forward && at + 1 >= self.pages.len() {
            local.done.set(100);
            local.playing.set(false);
            if let Some(on_end) = &self.on_end {
                on_end();
            }
            return;
        }
        local.done.set(0);
        self.at.set(if forward {
            at + 1
        } else {
            at.saturating_sub(1)
        });
    }

    fn bars(&self, done: Signal<u8>) -> Widget {
        let (at, count) = (self.at.clone(), self.pages.len());
        Builder::new(move |_| {
            let at = at.get();
            let bars = (0..count).map(|index| {
                let filled = match index.cmp(&at) {
                    std::cmp::Ordering::Less => 1.0,
                    std::cmp::Ordering::Equal => f32::from(done.get()) / 100.0,
                    std::cmp::Ordering::Greater => 0.0,
                };
                let bar = |color: Color| {
                    Container::new().height(3.0).decoration(
                        BoxDecoration::new()
                            .color(color)
                            .border_radius(BorderRadius::circular(1.5)),
                    )
                };
                let filled = FractionallySizedBox::new(bar(Color::WHITE)).width_factor(filled);
                let filled = Align::new(Alignment::CENTER_LEFT, filled);
                Expanded::new(Stack::new([
                    bar(Color::rgba(255, 255, 255, 90)).into(),
                    Widget::from(Positioned::fill(filled)),
                ]))
                .into()
            });
            Row::new(bars.collect::<Vec<Widget>>()).spacing(4.0).into()
        })
        .into()
    }

    fn build(&self, local: &Local) -> Widget {
        let at = self.at.get().min(self.pages.len().saturating_sub(1));
        let playing = local.playing.get();
        let half = |label: &str, forward: bool| -> Widget {
            let (reel, local) = (self.clone(), local.clone());
            let half = Pressable::new(label, |_, _| SizedBox::expand().into())
                .on_press(move || reel.go(&local, forward));
            Expanded::new(half).into()
        };
        let pause = local.playing.clone();
        let pause = Pressable::new(if playing { "Pause" } else { "Play" }, move |_, _| {
            let glyph = if playing { Glyph::Pause } else { Glyph::Play };
            Container::new()
                .width(28.0)
                .height(28.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(Color::rgba(0, 0, 0, 110))
                        .border_radius(BorderRadius::circular(14.0)),
                )
                .child(icon(glyph, 14.0, Color::WHITE))
                .into()
        })
        .radius(14.0)
        .on_press(move || {
            pause.set(!playing);
        });
        let page = self.pages.get(at).map(|(words, picture)| {
            let picture = Semantics::new(ExcludeSemantics::new(picture.clone()))
                .role(SemanticRole::Image)
                .label(words.clone());
            Positioned::fill(picture).into()
        });
        let over = [
            Widget::from(Positioned::fill(Row::new([
                half("Back", false),
                half("Next", true),
            ]))),
            Positioned::new(self.bars(local.done.clone()))
                .left(12.0)
                .right(12.0)
                .top(12.0)
                .into(),
            Positioned::new(pause).right(12.0).top(24.0).into(),
        ];
        let layers = Stack::new(page.into_iter().chain(over).collect::<Vec<Widget>>());
        let shown = SizedBox::new()
            .width(self.size.width)
            .height(self.size.height)
            .child(ClipRRect::new(BorderRadius::circular(16.0), layers));
        Semantics::new(self.keys(local, shown.into()))
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .value(format!("{} of {}", position(at) + 1.0, self.pages.len()))
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn keys(&self, local: &Local, child: Widget) -> Widget {
        let (reel, local) = (self.clone(), local.clone());
        Focus::new(child)
            .can_request_focus(false)
            .include_semantics(false)
            .on_key_event(move |_, event| {
                let forward = match event.code {
                    Code::ArrowLeft => false,
                    Code::ArrowRight => true,
                    _ => return KeyEventResult::Ignored,
                };
                if event.state.is_down() {
                    reel.go(&local, forward);
                }
                KeyEventResult::Handled
            })
            .into()
    }
}

impl From<Reel> for Widget {
    fn from(value: Reel) -> Self {
        Self::with_mounted_value(
            || Local {
                playing: Signal::new(true),
                done: Signal::new(0),
            },
            move |local, _| {
                let (reel, tick) = (value.clone(), local.clone());
                every(
                    value.each / 100,
                    local.playing.clone(),
                    move || {
                        let done = tick.done.get_untracked();
                        if done >= 100 {
                            reel.go(&tick, true);
                        } else {
                            tick.done.set(done + 1);
                        }
                    },
                    value.build(local),
                )
            },
        )
    }
}

// Adapted from Kibo UI, <https://github.com/shadcnblocks/kibo>, under the MIT License:
//
// Copyright (c) 2023 — Present shadcnblocks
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
