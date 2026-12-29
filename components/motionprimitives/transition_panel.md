# Transition panel

Panels that slide into each other's place, such as the steps of a setup.

```sh
cargo incular add motionprimitives/transition_panel
```

- Works with incular 0.1.6
- Also adds: motion

## Usage

```rust
use crate::ui::{
    button::{Button, ButtonVariant},
    card::Card, motionprimitives::transition_panel::TransitionPanel,
};
use incular::prelude::*;

const STEPS: [(&str, &str); 3] = [
    ("Pick a folder", "Everything in it is kept in step."),
    ("Name this computer", "Others see the name when you share."),
    ("All set", "Your files are on their way."),
];

pub fn preview() -> Widget {
    let active = Signal::new(0_usize);
    Builder::new(move |_| {
        let (back, next) = (active.clone(), active.clone());
        let panel = TransitionPanel::new(active.clone(), |index| {
            let (title, text) = STEPS[index];
            Card::new().title(title).description(text).into()
        });
        let buttons = Row::new([
            Button::new("Back")
                .variant(ButtonVariant::Outline)
                .enabled(active.get() > 0)
                .on_press(move || back.update(|step| *step -= 1)),
            Button::new("Next")
                .enabled(active.get() + 1 < STEPS.len())
                .on_press(move || next.update(|step| *step += 1)),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        SizedBox::new()
            .width(320.0)
            .child(
                Column::new([Widget::from(panel), buttons.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(12.0),
            )
            .into()
    })
    .into()
}
```

## ui/motionprimitives/transition_panel.rs

```rust
//! Panels that slide into each other's place, such as the steps of a setup.

use super::super::motion::glide;
use incular::{
    config::Clip,
    prelude::*,
    widgets::{AnimatedSize, BuildContext},
};
use std::{cell::Cell, rc::Rc, time::Duration};

/// Shows one panel. Later ones come in from the end, earlier ones from the
/// start, and the height follows.
#[derive(Clone)]
pub struct TransitionPanel {
    active: Signal<usize>,
    panel: Rc<dyn Fn(usize) -> Widget>,
}

/// The panel on screen and the side it came from.
struct Local(Cell<(usize, f32)>);

impl TransitionPanel {
    /// `panel` builds the panel of a number. Put what switches between them
    /// outside, or give focus a new place when a panel leaves.
    #[must_use]
    pub fn new(active: Signal<usize>, panel: impl Fn(usize) -> Widget + 'static) -> Self {
        Self {
            active,
            panel: Rc::new(panel),
        }
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        const DURATION: Duration = Duration::from_millis(250);
        const DISTANCE: f32 = 40.0;
        let active = self.active.get();
        let (before, mut side) = local.0.get();
        if active != before {
            side = if active > before { 1.0 } else { -1.0 };
            local.0.set((active, side));
        }
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let mirrored = if text == TextDirection::Rtl {
            -side
        } else {
            side
        };
        let panel = (self.panel)(active);
        // The first panel is just there.
        let start = if side == 0.0 { 1.0 } else { 0.0 };
        let moving = glide(start, 1.0, DURATION, move |part| {
            let offset = Offset::new((1.0 - part) * mirrored * DISTANCE, 0.0);
            Opacity::new(part, Transform::translation(offset, panel.clone())).into()
        });
        AnimatedSize::new(DURATION, moving.with_key(ValueKey::new(active)))
            .alignment(Alignment::TOP_CENTER)
            .clip_behavior(Clip::None)
            .into()
    }
}

impl From<TransitionPanel> for Widget {
    fn from(value: TransitionPanel) -> Self {
        let first = value.active.clone();
        Self::with_mounted_value(
            move || Local(Cell::new((first.get_untracked(), 0.0))),
            move |local, context| value.build(local, context),
        )
    }
}

// Adapted from Motion Primitives, <https://github.com/ibelick/motion-primitives>, under the MIT License:
//
// Copyright (c) 2024 ibelick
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
