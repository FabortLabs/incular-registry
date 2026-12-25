# Slide to confirm

A knob to push all the way across before something happens.

```sh
cargo incular add kokonutui/slide_to_confirm
```

- Works with incular 0.1.6
- Also adds: countdown, icon, letters, pressable, theme

## Usage

```rust
use crate::ui::kokonutui::slide_to_confirm::SlideToConfirm;
use incular::prelude::*;

pub fn preview() -> Widget {
    SizedBox::new()
        .width(320.0)
        .child(SlideToConfirm::new("Slide to pay", || {}).done("Paid"))
        .into()
}
```

## Examples

### Disabled

```rust
use crate::ui::kokonutui::slide_to_confirm::SlideToConfirm;
use incular::prelude::*;

pub fn disabled() -> Widget {
    let slide = SlideToConfirm::new("Fill in the address", || {}).enabled(false);
    SizedBox::new().width(300.0).child(slide).into()
}
```

## ui/kokonutui/slide_to_confirm.rs

```rust
//! A knob to push all the way across before something happens.

use super::super::{
    countdown::pause,
    icon::{Glyph, icon},
    letters::shimmer,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{BuildContext, ExcludeSemantics, HitTestBehavior, TweenAnimationBuilder},
};
use std::{cell::Cell, rc::Rc, time::Duration};

const HEIGHT: f32 = 48.0;
const INSET: f32 = 4.0;
const KNOB: f32 = HEIGHT - INSET - INSET;

/// As wide as its parent, which must be bounded. Arrow keys push the knob a
/// step at a time and End all the way; assistive technology can press it.
#[derive(Clone)]
pub struct SlideToConfirm {
    label: String,
    done: String,
    enabled: bool,
    on_confirm: Rc<dyn Fn()>,
}

#[derive(Clone)]
struct Local {
    /// How far the knob is, from 0 to 1.
    part: Signal<f32>,
    held: Signal<bool>,
    done: Signal<bool>,
    /// Where on the knob the pointer took hold, unless it missed.
    grip: Rc<Cell<Option<f32>>>,
}

impl SlideToConfirm {
    #[must_use]
    pub fn new(label: impl Into<String>, on_confirm: impl Fn() + 'static) -> Self {
        Self {
            label: label.into(),
            done: "Confirmed".into(),
            enabled: true,
            on_confirm: Rc::new(on_confirm),
        }
    }

    /// What it says for a moment afterwards.
    #[must_use]
    pub fn done(mut self, label: impl Into<String>) -> Self {
        self.done = label.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn confirm(&self, local: &Local) {
        if self.enabled && !local.done.get_untracked() {
            local.held.set(false);
            local.part.set(1.0);
            local.done.set(true);
            (self.on_confirm)();
        }
    }

    /// Lets go of the knob: it goes back unless it is nearly there.
    fn release(&self, local: &Local) {
        /// How far is far enough.
        const ENOUGH: f32 = 0.9;
        local.held.set(false);
        if local.part.get_untracked() >= ENOUGH {
            self.confirm(local);
        } else {
            local.part.set(0.0);
        }
    }

    fn knob(&self, local: &Local, mirrored: bool) -> Widget {
        let done = local.done.get();
        let (key, press) = ((self.clone(), local.clone()), (self.clone(), local.clone()));
        let label = if done { &self.done } else { &self.label };
        let push = move |by: f32| {
            let (value, local) = &key;
            if !local.done.get_untracked() {
                let part = (local.part.get_untracked() + by).clamp(0.0, 1.0);
                local.part.set(part);
                if part >= 1.0 {
                    value.confirm(local);
                }
            }
        };
        Pressable::new(label.clone(), move |theme, state| {
            let glyph = match (done, mirrored) {
                (true, _) => Glyph::Check,
                (false, true) => Glyph::ChevronLeft,
                (false, false) => Glyph::ChevronRight,
            };
            let fill = if state.hovered {
                mix(theme.primary, theme.background, 10)
            } else {
                theme.primary
            };
            Container::new()
                .width(KNOB)
                .height(KNOB)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(KNOB / 2.0)),
                )
                .child(Center::new(icon(glyph, 18.0, theme.primary_foreground)))
                .into()
        })
        .radius(KNOB / 2.0)
        .enabled(self.enabled)
        .semantics(|semantics| semantics.live_region(true))
        .on_key(move |event| {
            /// How far one press of an arrow key goes.
            const STEP: f32 = 0.2;
            match event.code {
                Code::ArrowRight => push(if mirrored { -STEP } else { STEP }),
                Code::ArrowLeft => push(if mirrored { STEP } else { -STEP }),
                Code::Home => push(-1.0),
                Code::End => push(1.0),
                // Enter would make it an ordinary button.
                Code::Enter | Code::NumpadEnter | Code::Space => {}
                _ => return false,
            }
            true
        })
        .on_press(move || {
            // The pointer has to slide it, so this is assistive technology.
            if press.1.grip.get().is_none() {
                press.0.confirm(&press.1);
            }
        })
        .into()
    }

    fn lay_out(&self, local: &Local, theme: &Theme, width: f32, mirrored: bool) -> Widget {
        let room = (width - KNOB - INSET - INSET).max(1.0);
        let (target, held, done) = (local.part.get(), local.held.get(), local.done.get());
        let knob = self.knob(local, mirrored);
        let style = Theme::label(theme.muted_foreground);
        let text = if done {
            Text::new(self.done.clone())
                .style(Theme::label(theme.foreground))
                .into()
        } else {
            shimmer(
                &self.label,
                &style,
                theme.foreground,
                Duration::from_secs(3),
            )
        };
        let text = Padding::new(EdgeInsets::symmetric(HEIGHT, 0.0), text);
        let filled = mix(theme.muted, theme.primary, 18);
        let moving = TweenAnimationBuilder::new(
            target,
            Duration::from_millis(if held { 0 } else { 250 }),
            move |_, part, _| {
                let along = part.clamp(0.0, 1.0) * room;
                let trail = Container::new().decoration(
                    BoxDecoration::new()
                        .color(filled)
                        .border_radius(BorderRadius::circular(HEIGHT / 2.0)),
                );
                let trail = PositionedDirectional::new(trail)
                    .start(0.0)
                    .top(0.0)
                    .bottom(0.0)
                    .width(along + HEIGHT);
                let faded = Opacity::new(
                    if done {
                        1.0
                    } else {
                        part.mul_add(-1.5, 1.0).max(0.0)
                    },
                    Center::new(ExcludeSemantics::new(text.clone())),
                );
                let knob = PositionedDirectional::new(knob.clone())
                    .start(INSET + along)
                    .top(INSET);
                Stack::new([
                    Widget::from(trail),
                    Positioned::fill(faded).into(),
                    knob.into(),
                ])
            },
        )
        .curve(Curve::EaseOut);
        Container::new()
            .width(width)
            .height(HEIGHT)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(HEIGHT / 2.0)),
            )
            .child(moving)
            .into()
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let mirrored = Directionality::maybe_of(context) == Some(TextDirection::Rtl);
        let (value, local) = (self.clone(), local.clone());
        let slider = LayoutBuilder::new(move |_, constraints| {
            let width = constraints.max_width();
            let (value, local) = (value.clone(), local.clone());
            value.gestures(&local, theme, width, mirrored)
        });
        Opacity::new(if self.enabled { 1.0 } else { 0.5 }, slider).into()
    }

    fn gestures(&self, local: &Local, theme: Theme, width: f32, mirrored: bool) -> Widget {
        let (drawn, seen) = (self.clone(), local.clone());
        let slider = Builder::new(move |_| {
            let slider = drawn.lay_out(&seen, &theme, width, mirrored);
            if !seen.done.get() {
                return slider;
            }
            let back = seen.clone();
            pause(Duration::from_secs(2), slider, move || {
                back.done.set(false);
                back.part.set(0.0);
            })
        });
        if !self.enabled {
            return slider.into();
        }
        let room = (width - KNOB - INSET - INSET).max(1.0);
        let along = move |x: f32| if mirrored { width - x } else { x };
        let (down, slide) = (local.clone(), local.clone());
        let (up, cancel) = ((self.clone(), local.clone()), (self.clone(), local.clone()));
        GestureDetector::new(slider)
            .behavior(HitTestBehavior::Opaque)
            .exclude_from_semantics(true)
            .on_horizontal_drag_down(move |details| {
                let place = along(details.local_position.x);
                let grip = down.part.get_untracked().mul_add(-room, place - INSET);
                let hit = (0.0..=KNOB).contains(&grip) && !down.done.get_untracked();
                down.grip.set(hit.then_some(grip));
            })
            .on_horizontal_drag_update(move |details| {
                if let Some(grip) = slide.grip.get() {
                    let part = (along(details.local_position.x) - grip - INSET) / room;
                    slide.held.set(true);
                    slide.part.set(part.clamp(0.0, 1.0));
                }
            })
            .on_horizontal_drag_end(move |_| {
                if up.1.grip.take().is_some() {
                    up.0.release(&up.1);
                }
            })
            .on_horizontal_drag_cancel(move || {
                if cancel.1.held.get_untracked() {
                    cancel.0.release(&cancel.1);
                }
            })
            .into()
    }
}

impl From<SlideToConfirm> for Widget {
    fn from(value: SlideToConfirm) -> Self {
        Self::with_mounted_value(
            || Local {
                part: Signal::new(0.0),
                held: Signal::new(false),
                done: Signal::new(false),
                grip: Rc::default(),
            },
            move |local, context| value.build(local, context),
        )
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
