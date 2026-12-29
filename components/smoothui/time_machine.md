# Time machine

Windows behind each other, back into the past.

```sh
cargo incular add smoothui/time_machine
```

- Works with incular 0.1.6
- Also adds: button, icon, letters, motion, theme

## Usage

```rust
use crate::ui::{smoothui::time_machine::TimeMachine, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |front, context| {
            let theme = Theme::of(context);
            let window = |title: &str, words: &str| {
                let words = Column::new([
                    Text::new(title.to_owned()).style(Theme::title(theme.card_foreground)),
                    Text::new(words.to_owned()).style(Theme::text(theme.muted_foreground)),
                ])
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(6.0);
                Container::new()
                    .padding(EdgeInsets::all(18.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(theme.card)
                            .border(Border::new(1.0, theme.border))
                            .border_radius(BorderRadius::circular(12.0))
                            .box_shadow(Theme::elevation()),
                    )
                    .child(words)
            };
            TimeMachine::new(
                "Versions of the plan",
                Size::new(300.0, 130.0),
                [
                    (
                        "Today, 14:20",
                        window("The plan", "Four chapters and a map."),
                    ),
                    ("Today, 09:05", window("The plan", "Four chapters.")),
                    ("Yesterday", window("Plan", "Three chapters, no map.")),
                    ("Monday", window("Ideas", "A list of ten places.")),
                    ("1 March", window("Untitled", "")),
                ],
                front.clone(),
            )
            .into()
        },
    )
}
```

## ui/smoothui/time_machine.rs

```rust
//! Windows behind each other, back into the past.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    letters::position,
    motion::glide,
    theme::Theme,
};
use incular::{
    config::Clip,
    prelude::*,
    widgets::{ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// The newest is the first. Go back with the buttons or by a press on a window
/// behind the front one.
#[derive(Clone)]
pub struct TimeMachine {
    label: String,
    windows: Rc<[(String, Widget)]>,
    front: Signal<usize>,
    size: Size,
}

/// How far a window behind looks out above the one in front of it.
const STEP: f32 = 18.0;
const SHOWN: f32 = 4.0;

impl TimeMachine {
    /// Each window has the name of its moment.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        size: Size,
        windows: impl IntoIterator<Item = (impl Into<String>, impl Into<Widget>)>,
        front: Signal<usize>,
    ) -> Self {
        let windows = windows.into_iter();
        Self {
            label: label.into(),
            windows: windows
                .map(|(name, window)| (name.into(), window.into()))
                .collect(),
            front,
            size,
        }
    }

    fn windows(&self, at: f32, front: usize) -> Widget {
        let room = STEP * SHOWN;
        let windows = self.windows.iter().enumerate().rev();
        let windows = windows.map(|(index, (_, window))| {
            let back = position(index) - at;
            // Those that were passed come out of the screen and are gone.
            let light = if back < 0.0 {
                back.mul_add(1.6, 1.0)
            } else {
                SHOWN - back
            };
            let scale = back.max(-1.0).mul_add(-0.07, 1.0);
            let window = SizedBox::new()
                .width(self.size.width)
                .height(self.size.height)
                .child(window.clone());
            let window = Transform::scale(scale, window).alignment(Alignment::TOP_CENTER);
            let window = Opacity::new(light.clamp(0.0, 1.0), window);
            let is_front = index == front;
            let window = ExcludeSemantics::new(window).excluding(!is_front);
            let choose = self.front.clone();
            let window: Widget = if index > front {
                GestureDetector::new(IgnorePointer::new(window))
                    .behavior(incular::widgets::HitTestBehavior::Opaque)
                    .exclude_from_semantics(true)
                    .on_tap_up(move |_| {
                        choose.set(index);
                    })
                    .into()
            } else {
                IgnorePointer::new(window).ignoring(!is_front).into()
            };
            let top = back.clamp(-1.0, SHOWN).mul_add(-STEP, room);
            let window = Positioned::new(window).left(0.0).top(top);
            Widget::from(KeyedSubtree::new(ValueKey::new(index), window))
        });
        SizedBox::new()
            .width(self.size.width)
            .height(self.size.height + room)
            .child(Stack::new(windows).clip_behavior(Clip::None))
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let last = self.windows.len().saturating_sub(1);
        let front = self.front.get().min(last);
        let (own, goal) = (self.clone(), position(front));
        let windows = glide(goal, goal, Duration::from_millis(450), move |at| {
            own.windows(at, front)
        });
        let button = |label: &str, glyph, to: Option<usize>| {
            let front = self.front.clone();
            let color = theme.foreground;
            Button::icon(label, move |_| icon(glyph, 16.0, color))
                .variant(ButtonVariant::Outline)
                .enabled(to.is_some())
                .on_press(move || {
                    if let Some(to) = to {
                        front.set(to);
                    }
                })
        };
        let name = self.windows.get(front).map(|(name, _)| name.clone());
        let name = Text::new(name.unwrap_or_default())
            .style(Theme::label(theme.foreground))
            .align(TextAlign::Center);
        let name = Semantics::new(name).live_region(true);
        let older = (front < last).then_some(front + 1);
        let bar = Row::new([
            Widget::from(button("Older", Glyph::ChevronLeft, older)),
            Expanded::new(name).into(),
            button("Newer", Glyph::ChevronRight, front.checked_sub(1)).into(),
        ]);
        let bar = SizedBox::new().width(self.size.width).child(bar);
        let all = Column::new([windows, bar.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(14.0);
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .explicit_child_nodes(true)
            .into()
    }
}

impl From<TimeMachine> for Widget {
    fn from(value: TimeMachine) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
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
