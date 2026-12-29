# Time picker

A time to type, or to pick from columns.

```sh
cargo incular add diceui/time_picker
```

- Works with incular 0.1.6
- Also adds: button, icon, letters, popover, pressable, roving, roving_group, scroll_area, theme

## Usage

```rust
use crate::ui::diceui::time_picker::{TimeOfDay, TimePicker};
use incular::prelude::*;

fn example(time: Option<TimeOfDay>, build: fn(Signal<Option<TimeOfDay>>) -> TimePicker) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(time),
        move |time, _| {
            let picker = build(time.clone());
            Align::new(Alignment::TOP_CENTER, picker)
                .height_factor(1.0)
                .into()
        },
    )
}

pub fn preview() -> Widget {
    example(TimeOfDay::new(14, 30, 0), |time| {
        TimePicker::new("Pickup time", time)
    })
}
```

## Examples

### Twelve hours

```rust
use crate::ui::diceui::time_picker::{TimeOfDay, TimePicker};
use incular::prelude::*;

fn example(time: Option<TimeOfDay>, build: fn(Signal<Option<TimeOfDay>>) -> TimePicker) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(time),
        move |time, _| {
            let picker = build(time.clone());
            Align::new(Alignment::TOP_CENTER, picker)
                .height_factor(1.0)
                .into()
        },
    )
}

pub fn twelve_hours() -> Widget {
    example(TimeOfDay::new(9, 15, 0), |time| {
        TimePicker::new("Meeting time", time)
            .twelve_hours()
            .minute_step(15)
    })
}
```

### With seconds

```rust
use crate::ui::diceui::time_picker::{TimeOfDay, TimePicker};
use incular::prelude::*;

fn example(time: Option<TimeOfDay>, build: fn(Signal<Option<TimeOfDay>>) -> TimePicker) -> Widget {
    Widget::with_mounted_value(
        move || Signal::new(time),
        move |time, _| {
            let picker = build(time.clone());
            Align::new(Alignment::TOP_CENTER, picker)
                .height_factor(1.0)
                .into()
        },
    )
}

pub fn seconds() -> Widget {
    example(None, |time| TimePicker::new("Lap time", time).seconds())
}
```

## ui/diceui/time_picker.rs

```rust
//! A time to type, or to pick from columns.

use super::super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    letters::position,
    popover::Popover,
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::{prelude::*, widgets::ExcludeSemantics};
use std::{cell::Cell, fmt, rc::Rc};

/// A time of day.
#[derive(Clone, Copy, Debug, Default, Eq, Ord, PartialEq, PartialOrd)]
pub struct TimeOfDay {
    hour: u8,
    minute: u8,
    second: u8,
}

impl TimeOfDay {
    /// `None` if there is no such time.
    #[must_use]
    pub const fn new(hour: u8, minute: u8, second: u8) -> Option<Self> {
        if hour < 24 && minute < 60 && second < 60 {
            Some(Self {
                hour,
                minute,
                second,
            })
        } else {
            None
        }
    }

    #[must_use]
    pub const fn hour(self) -> u8 {
        self.hour
    }

    #[must_use]
    pub const fn minute(self) -> u8 {
        self.minute
    }

    #[must_use]
    pub const fn second(self) -> u8 {
        self.second
    }
}

impl fmt::Display for TimeOfDay {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            hour,
            minute,
            second,
        } = self;
        write!(formatter, "{hour:02}:{minute:02}:{second:02}")
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Part {
    Hour,
    Minute,
    Second,
    /// Before or after noon.
    Half,
}

impl Part {
    const fn name(self) -> &'static str {
        match self {
            Self::Hour => "Hour",
            Self::Minute => "Minute",
            Self::Second => "Second",
            Self::Half => "AM or PM",
        }
    }
}

/// The time is a signal you own, and `None` until one is given.
///
/// Digits, Up and Down change the part that has focus; Left and Right go to
/// the next; Backspace clears the time.
#[derive(Clone)]
pub struct TimePicker {
    label: String,
    time: Signal<Option<TimeOfDay>>,
    twelve: bool,
    seconds: bool,
    minute_step: u8,
    enabled: bool,
}

struct Local {
    nodes: [FocusNode; 4],
    /// The part that is being typed, and its first digit.
    typed: Cell<Option<(Part, u8)>>,
}

impl TimePicker {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(label: impl Into<String>, time: Signal<Option<TimeOfDay>>) -> Self {
        Self {
            label: label.into(),
            time,
            twelve: false,
            seconds: false,
            minute_step: 1,
            enabled: true,
        }
    }

    /// Counts to twelve, twice a day.
    #[must_use]
    pub const fn twelve_hours(mut self) -> Self {
        self.twelve = true;
        self
    }

    #[must_use]
    pub const fn seconds(mut self) -> Self {
        self.seconds = true;
        self
    }

    /// How far apart the minutes are that are offered. Any can be typed.
    #[must_use]
    pub const fn minute_step(mut self, step: u8) -> Self {
        self.minute_step = if step == 0 { 1 } else { step };
        self
    }

    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    fn parts(&self) -> Vec<Part> {
        let mut parts = vec![Part::Hour, Part::Minute];
        if self.seconds {
            parts.push(Part::Second);
        }
        if self.twelve {
            parts.push(Part::Half);
        }
        parts
    }

    /// What a part can be, as it is shown.
    fn values(&self, part: Part) -> Vec<u8> {
        match part {
            Part::Hour if self.twelve => std::iter::once(12).chain(1..12).collect(),
            Part::Hour => (0..24).collect(),
            Part::Minute => (0..60).step_by(self.minute_step.into()).collect(),
            Part::Second => (0..60).collect(),
            Part::Half => vec![0, 1],
        }
    }

    /// A part of a time, as it is shown.
    const fn shown(&self, part: Part, time: TimeOfDay) -> u8 {
        match part {
            Part::Hour if self.twelve => match time.hour % 12 {
                0 => 12,
                hour => hour,
            },
            Part::Hour => time.hour,
            Part::Minute => time.minute,
            Part::Second => time.second,
            Part::Half => time.hour / 12,
        }
    }

    fn text(part: Part, value: u8) -> String {
        match (part, value) {
            (Part::Half, 0) => "AM".into(),
            (Part::Half, _) => "PM".into(),
            _ => format!("{value:02}"),
        }
    }

    /// Changes a part to what it is to be shown as.
    fn set(&self, part: Part, value: u8) {
        let mut time = self.time.get_untracked().unwrap_or_default();
        match part {
            Part::Hour if self.twelve => time.hour = time.hour / 12 * 12 + value % 12,
            Part::Hour => time.hour = value % 24,
            Part::Minute => time.minute = value % 60,
            Part::Second => time.second = value % 60,
            Part::Half => time.hour = time.hour % 12 + value * 12,
        }
        self.time.set(Some(time));
    }

    /// Goes to the next value of a part, or the one before.
    fn turn(&self, part: Part, up: bool) {
        let values = self.values(part);
        let time = self.time.get_untracked();
        let now = time.map(|time| self.shown(part, time));
        let at = now.and_then(|now| values.iter().position(|value| *value == now));
        // From between two values it goes to the nearest in that direction.
        let next = match (at, now) {
            (Some(at), _) if up => values.get(at + 1).or_else(|| values.first()),
            (Some(at), _) => at
                .checked_sub(1)
                .map_or_else(|| values.last(), |before| values.get(before)),
            (None, Some(now)) if up => {
                let after = values.iter().find(|value| **value > now);
                after.or_else(|| values.first())
            }
            (None, Some(now)) => values.iter().rfind(|value| **value < now),
            (None, None) => values.first(),
        };
        if let Some(next) = next {
            self.set(part, *next);
        }
    }

    /// Takes a digit. Returns whether the part is complete with it.
    fn digit(&self, part: Part, digit: u8, local: &Local) -> bool {
        let (least, most) = match part {
            Part::Hour if self.twelve => (1, 12),
            Part::Hour => (0, 23),
            Part::Minute | Part::Second => (0, 59),
            Part::Half => return false,
        };
        let first = local.typed.take().filter(|(typed, _)| *typed == part);
        let both = first.map(|(_, first)| first * 10 + digit);
        let value = both.filter(|both| *both <= most).unwrap_or(digit);
        if value >= least {
            self.set(part, value);
        }
        // No second digit can follow after some.
        let done = both == Some(value) || digit * 10 > most;
        if !done {
            local.typed.set(Some((part, digit)));
        }
        done
    }

    fn on_key(&self, index: usize, event: &KeyboardEvent, local: &Local) -> bool {
        let parts = self.parts();
        let part = parts[index];
        let go = |index: Option<usize>| {
            let index = index.filter(|index| *index < parts.len());
            if let Some(node) = index.and_then(|index| local.nodes.get(index)) {
                node.request_focus();
            }
        };
        let letter = match &event.key {
            KeyboardKey::Character(text) => text.chars().next(),
            KeyboardKey::Named(_) => None,
        };
        match (event.code, letter) {
            (Code::ArrowUp, _) => self.turn(part, true),
            (Code::ArrowDown, _) => self.turn(part, false),
            (Code::ArrowLeft, _) => go(index.checked_sub(1)),
            (Code::ArrowRight, _) => go(Some(index + 1)),
            (Code::Backspace | Code::Delete, _) => {
                self.time.set(None);
            }
            (_, Some(letter @ '0'..='9')) => {
                let digit = letter
                    .to_digit(10)
                    .and_then(|digit| u8::try_from(digit).ok());
                if self.digit(part, digit.unwrap_or_default(), local) {
                    go(Some(index + 1));
                }
                return true;
            }
            (_, Some('a' | 'A')) if part == Part::Half => self.set(part, 0),
            (_, Some('p' | 'P')) if part == Part::Half => self.set(part, 1),
            _ => return false,
        }
        local.typed.set(None);
        true
    }

    fn part(&self, index: usize, local: &Rc<Local>) -> Widget {
        let part = self.parts()[index];
        let time = self.time.get();
        let value = time.map(|time| self.shown(part, time));
        let shown = value.map_or_else(|| "--".into(), |value| Self::text(part, value));
        let said = value.map_or_else(|| "Empty".into(), |value| Self::text(part, value));
        let (keys, own) = (self.clone(), local.clone());
        let (up, down) = (self.clone(), self.clone());
        let node = local.nodes[index].clone();
        Pressable::new(part.name(), move |theme, state| {
            let fill = if state.focus_visible || state.hovered {
                theme.accent
            } else {
                Color::TRANSPARENT
            };
            let color = if value.is_some() {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let text = Text::new(shown.clone()).style(Theme::text(color));
            let face = Container::new()
                .width(28.0)
                .height(26.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(5.0)),
                )
                .child(text);
            ExcludeSemantics::new(face).into()
        })
        .enabled(self.enabled)
        .radius(5.0)
        .focus_node(node)
        .semantics(move |semantics| {
            let (up, down) = (up.clone(), down.clone());
            semantics
                .role(SemanticRole::Slider)
                .value(said.clone())
                .on_increase(move || up.turn(part, true))
                .on_decrease(move || down.turn(part, false))
        })
        .on_key(move |event| keys.on_key(index, event, &own))
        .into()
    }

    /// The values of a part, one under the other.
    fn column(&self, part: Part, theme: &Theme) -> Widget {
        const ROW: f32 = 30.0;
        const SHOWN: f32 = 6.5;
        let time = self.time.get();
        let values = self.values(part);
        let now = time.map(|time| self.shown(part, time));
        let picked = values.iter().position(|value| Some(*value) == now);
        let choices = values.into_iter().map(|value| {
            let own = self.clone();
            Choice {
                enabled: true,
                control: Rc::new(move |picked| choice(Self::text(part, value), picked)),
                on_select: Rc::new(move || own.set(part, value)),
            }
        });
        let start = picked.map_or(0.0, |picked| (position(picked) - 2.0).max(0.0) * ROW);
        let choices = RovingGroup::new(Direction::Vertical, choices, picked, |choices| {
            Column::new(choices)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        });
        let choices = Widget::with_mounted_value_and_deactivate(
            move || ScrollController::new().with_initial_scroll_offset(start),
            move |scroll, _| {
                // Room for the ring around the focused one.
                let around = EdgeInsets::symmetric(3.0, 3.0);
                ScrollArea::new(Padding::new(around, choices.clone()))
                    .controller(scroll.clone())
                    .into()
            },
            |_| {},
        );
        let name = Text::new(part.name()).style(Theme::small(theme.muted_foreground));
        let name = ExcludeSemantics::new(Center::new(name).height_factor(1.0));
        let choices = SizedBox::new().height(ROW * SHOWN).child(choices);
        let column = Column::new([Widget::from(name), choices.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0);
        let column = Semantics::new(column)
            .role(SemanticRole::RadioGroup)
            .label(part.name())
            .container(true)
            .explicit_child_nodes(true);
        SizedBox::new().width(68.0).child(column).into()
    }

    fn build(&self, local: &Rc<Local>, theme: &Theme) -> Widget {
        let parts = self.parts();
        let mut fields = Vec::new();
        for (index, part) in parts.iter().enumerate() {
            if index > 0 && *part != Part::Half {
                let between = Text::new(":").style(Theme::text(theme.muted_foreground));
                fields.push(ExcludeSemantics::new(between).into());
            }
            fields.push(self.part(index, local));
        }
        let own = self.clone();
        let trigger = Button::icon("Pick a time", |color| icon(Glyph::ChevronDown, 16.0, color))
            .variant(ButtonVariant::Ghost)
            .enabled(self.enabled);
        let popover = Popover::new(trigger, move |context, _| {
            let theme = Theme::of(context);
            let columns = own.parts().into_iter().map(|part| own.column(part, &theme));
            Row::new(columns)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0)
                .into()
        });
        fields.push(popover.into());
        let fields = Row::new(fields)
            .main_axis_size(MainAxisSize::Min)
            .spacing(2.0);
        let field = Container::new()
            .height(40.0)
            .padding(EdgeInsets::only(6.0, 0.0, 1.0, 0.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.input))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(fields);
        let light = if self.enabled { 1.0 } else { 0.5 };
        Semantics::new(Opacity::new(light, field))
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

fn choice(name: String, picked: bool) -> Pressable {
    Pressable::new(name.clone(), move |theme, state| {
        let (fill, color) = if picked {
            (theme.primary, theme.primary_foreground)
        } else if state.hovered {
            (theme.accent, theme.accent_foreground)
        } else {
            (Color::TRANSPARENT, theme.popover_foreground)
        };
        let text = Text::new(name.clone()).style(Theme::text(color));
        let face = Container::new()
            .height(30.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(6.0)),
            )
            .child(text);
        ExcludeSemantics::new(face).into()
    })
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(picked))
}

impl From<TimePicker> for Widget {
    fn from(value: TimePicker) -> Self {
        Self::with_mounted_value_and_deactivate(
            || {
                Rc::new(Local {
                    nodes: std::array::from_fn(|_| FocusNode::new()),
                    typed: Cell::new(None),
                })
            },
            move |local, context| value.build(local, &Theme::of(context)),
            |_| {},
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
