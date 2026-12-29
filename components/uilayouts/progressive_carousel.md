# Progressive carousel

Slides that go on by themselves, each with a bar that fills until the next.

```sh
cargo incular add uilayouts/progressive_carousel
```

- Works with incular 0.1.6
- Also adds: motion, pressable, theme, timer

## Usage

```rust
use crate::ui::{
    theme::hex, uilayouts::progressive_carousel::{ProgressiveCarousel, ProgressiveSlide},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your pictures go here.
    let picture = |from, to| {
        let light = GradientStops::even(&[hex(from), hex(to)]);
        Container::new().background(LinearGradient::new(
            Offset::ZERO,
            Offset::new(400.0, 220.0),
            light,
        ))
    };
    ProgressiveCarousel::new(
        "Places",
        Signal::new(0),
        [
            ProgressiveSlide::new("Harbour", picture(0x0e_74_90, 0x6e_e7_b7)),
            ProgressiveSlide::new("Forest", picture(0x14_53_2d, 0xbe_f2_65)),
            ProgressiveSlide::new("Desert", picture(0xb4_53_09, 0xfd_e0_47)),
        ],
    )
    .height(220.0)
    .into()
}
```

## ui/uilayouts/progressive_carousel.rs

```rust
//! Slides that go on by themselves, each with a bar that fills until the next.

use super::super::{
    motion::glide,
    pressable::Pressable,
    theme::{Theme, mix},
    timer::every,
};
use incular::{prelude::*, widgets::BuildContext};
use std::{rc::Rc, time::Duration};

#[derive(Clone)]
pub struct ProgressiveSlide {
    title: String,
    picture: Widget,
}

impl ProgressiveSlide {
    /// `picture` fills its place, so it should crop itself.
    #[must_use]
    pub fn new(title: impl Into<String>, picture: impl Into<Widget>) -> Self {
        Self {
            title: title.into(),
            picture: picture.into(),
        }
    }
}

/// Which slide shows is a signal you own. It waits while the pointer is over
/// it, and never moves by itself for people who want less motion.
#[derive(Clone)]
pub struct ProgressiveCarousel {
    label: String,
    current: Signal<usize>,
    slides: Rc<[ProgressiveSlide]>,
    each: Duration,
    height: f32,
}

struct Local {
    /// How much of the time of the current slide is over.
    part: Signal<f32>,
    running: Signal<bool>,
}

impl ProgressiveCarousel {
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        current: Signal<usize>,
        slides: impl IntoIterator<Item = ProgressiveSlide>,
    ) -> Self {
        Self {
            label: label.into(),
            current,
            slides: slides.into_iter().collect(),
            each: Duration::from_secs(5),
            height: 260.0,
        }
    }

    /// How long a slide stays. Defaults to 5 seconds.
    #[must_use]
    pub const fn each(mut self, each: Duration) -> Self {
        self.each = each;
        self
    }

    /// Of the pictures. Defaults to 260.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    fn button(&self, index: usize, part: &Signal<f32>) -> Widget {
        let on = index == self.current.get();
        let (current, whole) = (self.current.clone(), part.clone());
        let (title, part) = (self.slides[index].title.clone(), part.clone());
        let button = Pressable::new(title.clone(), move |theme, state| {
            let color = if on || state.hovered {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let title = Text::new(title.clone())
                .style(Theme::label(color))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let (full, theme, part) = (on, *theme, part.clone());
            let bar = Builder::new(move |_| {
                let part = if full { part.get() } else { 0.0 };
                // It fills evenly, and empties at once.
                let from = if part <= 0.0 { 0.0 } else { part };
                let fill = glide(from, from, TICK, move |part| {
                    let fill = Container::new().height(3.0).color(theme.foreground);
                    Align::new(
                        Alignment::CENTER_LEFT,
                        FractionallySizedBox::new(fill).width_factor(part),
                    )
                    .into()
                });
                Container::new()
                    .width(f32::INFINITY)
                    .height(3.0)
                    .color(mix(theme.foreground, theme.background, 85))
                    .child(fill)
                    .into()
            });
            Column::new([
                Widget::from(ClipRRect::new(1.5, bar)),
                Padding::new(EdgeInsets::symmetric(0.0, 8.0), title).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .into()
        })
        .semantics(move |semantics| semantics.selected(on))
        .on_press(move || {
            whole.set(0.0);
            current.set(index);
        });
        Expanded::new(button).into()
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let current = self.current.get();
        let slides = self.slides.iter().enumerate().map(|(index, slide)| {
            let light = if index == current { 1.0 } else { 0.0 };
            let quick = Duration::from_millis(400);
            Positioned::fill(AnimatedOpacity::new(light, quick, slide.picture.clone()))
        });
        let theme = Theme::of(context);
        let picture = ClipRRect::new(theme.radius * 1.5, Stack::new(slides));
        let picture = SizedBox::new()
            .width(f32::INFINITY)
            .height(self.height)
            .child(picture);
        let title = self.slides.get(current).map(|slide| slide.title.clone());
        let picture = Semantics::new(picture)
            .role(SemanticRole::Image)
            .label(title.unwrap_or_default())
            .container(true);
        let buttons = (0..self.slides.len()).map(|index| self.button(index, &local.part));
        let parts = Column::new([
            Widget::from(picture),
            Row::new(buttons).spacing(12.0).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(16.0);
        let (enter, exit) = (local.running.clone(), local.running.clone());
        let parts = MouseRegion::new(parts)
            .on_enter(move |_| {
                enter.set(false);
            })
            .on_exit(move |_| {
                exit.set(true);
            });
        let parts = Semantics::new(parts)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        if context.disable_animations() || self.slides.len() < 2 {
            return parts.into();
        }
        let (part, shown, count) = (local.part.clone(), self.current.clone(), self.slides.len());
        let step = TICK.as_secs_f32() / self.each.as_secs_f32().max(TICK.as_secs_f32());
        every(
            TICK,
            local.running.clone(),
            move || {
                let over = part.get_untracked() + step;
                if over >= 1.0 {
                    part.set(0.0);
                    shown.update(|shown| *shown = (*shown + 1) % count);
                } else {
                    part.set(over);
                }
            },
            parts,
        )
    }
}

/// How often the bar moves on.
const TICK: Duration = Duration::from_millis(100);

impl From<ProgressiveCarousel> for Widget {
    fn from(value: ProgressiveCarousel) -> Self {
        Self::with_mounted_value(
            || Local {
                part: Signal::new(0.0),
                running: Signal::new(true),
            },
            move |local, context| value.build(local, context),
        )
    }
}

// Adapted from UI Layouts, <https://github.com/ui-layouts/uilayouts>, under the MIT License:
//
// Copyright (c) 2024 UI LAYOUT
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
