# Speed dial

A round button that brings out more buttons.

```sh
cargo incular add diceui/speed_dial
```

- Works with incular 0.1.6
- Also adds: icon, letters, motion, pressable, theme

## Usage

```rust
use crate::ui::{
    diceui::speed_dial::{SpeedAction, SpeedDial},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

fn actions() -> [SpeedAction; 3] {
    [
        SpeedAction::new("Send", |color| vector(lucide::SEND, 18.0, color), || {}),
        SpeedAction::new("Plan", |color| vector(lucide::CALENDAR, 18.0, color), || {}),
        SpeedAction::new(
            "Archive",
            |color| vector(lucide::ARCHIVE, 18.0, color),
            || {},
        ),
    ]
}

pub fn preview() -> Widget {
    SpeedDial::new("Actions", actions()).into()
}
```

Its icons: `cargo incular add icons/lucide/archive icons/lucide/calendar icons/lucide/send`

## Examples

### With labels

```rust
use crate::ui::{
    diceui::speed_dial::{SpeedAction, SpeedDial},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

fn actions() -> [SpeedAction; 3] {
    [
        SpeedAction::new("Send", |color| vector(lucide::SEND, 18.0, color), || {}),
        SpeedAction::new("Plan", |color| vector(lucide::CALENDAR, 18.0, color), || {}),
        SpeedAction::new(
            "Archive",
            |color| vector(lucide::ARCHIVE, 18.0, color),
            || {},
        ),
    ]
}

pub fn labels() -> Widget {
    SpeedDial::new("Actions", actions()).labels().into()
}
```

Its icons: `cargo incular add icons/lucide/archive icons/lucide/calendar icons/lucide/send`

### To the right

```rust
use crate::ui::{
    diceui::speed_dial::{SpeedAction, SpeedDial, SpeedSide},
    icons::lucide, vector::vector,
};
use incular::prelude::*;

fn actions() -> [SpeedAction; 3] {
    [
        SpeedAction::new("Send", |color| vector(lucide::SEND, 18.0, color), || {}),
        SpeedAction::new("Plan", |color| vector(lucide::CALENDAR, 18.0, color), || {}),
        SpeedAction::new(
            "Archive",
            |color| vector(lucide::ARCHIVE, 18.0, color),
            || {},
        ),
    ]
}

pub fn right() -> Widget {
    SpeedDial::new("Actions", actions())
        .side(SpeedSide::Right)
        .into()
}
```

Its icons: `cargo incular add icons/lucide/archive icons/lucide/calendar icons/lucide/send`

## ui/diceui/speed_dial.rs

```rust
//! A round button that brings out more buttons.

use super::super::{
    icon::{Glyph, icon},
    letters::position,
    motion::glide,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{ExcludeFocus, ExcludeSemantics},
};
use std::{rc::Rc, time::Duration};

type Icon = Rc<dyn Fn(Color) -> Widget>;

/// One of the buttons that come out.
#[derive(Clone)]
pub struct SpeedAction {
    label: String,
    icon: Icon,
    on_press: Rc<dyn Fn()>,
}

impl SpeedAction {
    /// The icon is about 18 wide.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        icon: impl Fn(Color) -> Widget + 'static,
        on_press: impl Fn() + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: Rc::new(icon),
            on_press: Rc::new(on_press),
        }
    }
}

/// The side on which the buttons come out.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpeedSide {
    #[default]
    Up,
    Down,
    Left,
    Right,
}

/// Escape, a second press and an action close it. It keeps the room for its
/// buttons.
#[derive(Clone)]
pub struct SpeedDial {
    label: String,
    actions: Rc<[SpeedAction]>,
    side: SpeedSide,
    labels: bool,
}

const MAIN: f32 = 52.0;
const SMALL: f32 = 40.0;
const GAP: f32 = 12.0;

impl SpeedDial {
    #[must_use]
    pub fn new(label: impl Into<String>, actions: impl IntoIterator<Item = SpeedAction>) -> Self {
        Self {
            label: label.into(),
            actions: actions.into_iter().collect(),
            side: SpeedSide::default(),
            labels: false,
        }
    }

    #[must_use]
    pub fn side(mut self, side: SpeedSide) -> Self {
        self.side = side;
        self
    }

    /// Shows the labels beside buttons that come out up or down.
    #[must_use]
    pub fn labels(mut self) -> Self {
        self.labels = true;
        self
    }

    fn action(open: &Signal<bool>, action: &SpeedAction) -> Widget {
        let (draw, press) = (action.icon.clone(), action.on_press.clone());
        let open = open.clone();
        Pressable::new(action.label.clone(), move |theme, state| {
            let fill = if state.hovered || state.pressed {
                theme.accent
            } else {
                theme.background
            };
            Container::new()
                .width(SMALL)
                .height(SMALL)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(SMALL / 2.0))
                        .box_shadow(Theme::elevation()),
                )
                .child(draw(theme.foreground))
                .into()
        })
        .radius(SMALL / 2.0)
        .on_press(move || {
            open.set(false);
            press();
        })
        .into()
    }

    /// The buttons when `shown`, from 0 to 1, of their way is done.
    fn actions(&self, open: &Signal<bool>, theme: &Theme, shown: f32) -> Vec<Widget> {
        let count = position(self.actions.len());
        let far = |index: usize| (SMALL + GAP).mul_add(position(index), MAIN + GAP);
        let actions = self.actions.iter().enumerate().flat_map(|(index, action)| {
            // One after the other.
            let own = shown.mul_add(count.mul_add(0.3, 0.7), -0.3 * position(index));
            let own = (own / 0.7).clamp(0.0, 1.0);
            let button = Transform::scale(own.mul_add(0.5, 0.5), Self::action(open, action));
            let button = Opacity::new(own, button);
            let (away, beside) = (far(index), (MAIN - SMALL) / 2.0);
            let place = |child: Widget, beside: f32| {
                let child = Positioned::new(child);
                match self.side {
                    SpeedSide::Up => child.bottom(away).left(beside),
                    SpeedSide::Down => child.top(away).left(beside),
                    SpeedSide::Left => child.right(away).top(beside),
                    SpeedSide::Right => child.left(away).top(beside),
                }
            };
            let upright = matches!(self.side, SpeedSide::Up | SpeedSide::Down);
            let label = (self.labels && upright).then(|| {
                let label = Text::new(action.label.clone())
                    .style(Theme::small(theme.foreground).font_weight(FontWeight::MEDIUM))
                    .max_lines(Some(1));
                let label = Container::new()
                    .height(SMALL)
                    .alignment(Alignment::CENTER_LEFT)
                    .child(label);
                let label = ExcludeSemantics::new(Opacity::new(own, label));
                place(label.into(), beside + SMALL + 8.0).into()
            });
            std::iter::once(place(button.into(), beside).into()).chain(label)
        });
        actions.collect()
    }

    fn main(&self, open: &Signal<bool>) -> Widget {
        let (is_open, press) = (open.get(), open.clone());
        Pressable::new(self.label.clone(), move |theme, state| {
            let shade = if state.hovered || state.pressed {
                12
            } else {
                0
            };
            let theme = *theme;
            let turned = if is_open { 1.0 } else { 0.0 };
            let time = Duration::from_millis(200);
            let plus = glide(turned, turned, time, move |turned| {
                let plus = icon(Glyph::Plus, 22.0, theme.primary_foreground);
                Transform::rotation(turned * std::f32::consts::FRAC_PI_4, plus).into()
            });
            Container::new()
                .width(MAIN)
                .height(MAIN)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(mix(theme.primary, theme.background, shade))
                        .border_radius(BorderRadius::circular(MAIN / 2.0))
                        .box_shadow(Theme::elevation()),
                )
                .child(plus)
                .into()
        })
        .radius(MAIN / 2.0)
        .semantics(move |semantics| semantics.expanded(is_open))
        .on_press(move || {
            press.set(!is_open);
        })
        .into()
    }

    fn build(&self, open: &Signal<bool>, theme: &Theme) -> Widget {
        let is_open = open.get();
        let shown = if is_open { 1.0 } else { 0.0 };
        let (own, signal, theme) = (self.clone(), open.clone(), *theme);
        let actions = glide(shown, shown, Duration::from_millis(250), move |shown| {
            Stack::new(own.actions(&signal, &theme, shown)).into()
        });
        let actions = ExcludeFocus::new(ExcludeSemantics::new(actions).excluding(!is_open));
        let actions = IgnorePointer::new(actions.excluding(!is_open)).ignoring(!is_open);
        let main = Positioned::new(self.main(open));
        let main = match self.side {
            SpeedSide::Up => main.bottom(0.0).left(0.0),
            SpeedSide::Down | SpeedSide::Right => main.top(0.0).left(0.0),
            SpeedSide::Left => main.top(0.0).right(0.0),
        };
        let long = (SMALL + GAP).mul_add(position(self.actions.len()), MAIN);
        let across = if self.labels { 180.0 } else { MAIN };
        let (width, height) = match self.side {
            SpeedSide::Up | SpeedSide::Down => (across, long),
            SpeedSide::Left | SpeedSide::Right => (long, MAIN),
        };
        SizedBox::new()
            .width(width)
            .height(height)
            // The main button comes first for the keyboard.
            .child(Stack::new([main, Positioned::fill(actions)]))
            .into()
    }
}

impl From<SpeedDial> for Widget {
    fn from(value: SpeedDial) -> Self {
        Self::with_mounted_value(
            || Signal::new(false),
            move |open, context| {
                let close = open.clone();
                Focus::new(value.build(open, &Theme::of(context)))
                    .can_request_focus(false)
                    .include_semantics(false)
                    .on_key_event(move |_, event| {
                        let escapes = event.state.is_down() && event.code == Code::Escape;
                        if escapes && close.set(false) {
                            KeyEventResult::Handled
                        } else {
                            KeyEventResult::Ignored
                        }
                    })
                    .into()
            },
        )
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
```
