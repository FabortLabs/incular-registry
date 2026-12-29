# Calendar

A month of days to pick one date or a range from.

```sh
cargo incular add calendar
```

- Works with incular 0.1.6
- Also adds: button, date, icon, pressable, theme

## Usage

```rust
use crate::ui::{calendar::Calendar, now::now};
use incular::prelude::*;

pub fn preview() -> Widget {
    let day = Signal::new(None);
    now(move |now| Calendar::new(day.clone(), now.date()).into())
}
```

## Examples

### Range

The first pick is the start and the second the end.

```rust
use crate::ui::{
    calendar::{Calendar, DateRange},
    date::Date,
};
use incular::prelude::*;

pub fn range() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    let stay = Signal::new(Some(DateRange {
        start: today.add_days(4),
        end: Some(today.add_days(9)),
    }));
    Calendar::range(stay, today).into()
}
```

### First and last day

Days before `min` and after `max` cannot be picked.

```rust
use crate::ui::{calendar::Calendar, date::Date};
use incular::prelude::*;

pub fn limits() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    Calendar::new(Signal::new(None), today)
        .min(today)
        .max(today.add_days(14))
        .into()
}
```

### Start of the week

```rust
use crate::ui::{calendar::Calendar, date::{Date, Weekday}};
use incular::prelude::*;

pub fn week_start() -> Widget {
    let today = Date::new(2026, 3, 5).unwrap_or(Date::MIN);
    Calendar::new(Signal::new(Some(today)), today)
        .week_start(Weekday::Sunday)
        .into()
}
```

## ui/calendar.rs

```rust
//! A month of days to pick one date or a range from.

use super::{
    button::{Button, ButtonVariant},
    date::{Date, Weekday},
    icon::{Glyph, icon},
    pressable::{Interaction, Pressable},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{BuildContext, ExcludeSemantics},
};
use std::rc::Rc;

const CELL: f32 = 36.0;
/// Six weeks, so that the height is the same in every month.
const CELLS: usize = 42;

/// A first and last day. The last is missing until the user picks it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DateRange {
    pub start: Date,
    pub end: Option<Date>,
}

impl DateRange {
    /// The range after `date` is picked: it completes a started range, or
    /// starts a new one when the range is complete or `date` is earlier.
    #[must_use]
    pub fn pick(range: Option<Self>, date: Date) -> Self {
        match range {
            Some(Self { start, end: None }) if date >= start => Self {
                start,
                end: Some(date),
            },
            _ => Self {
                start: date,
                end: None,
            },
        }
    }

    #[must_use]
    pub fn contains(&self, date: Date) -> bool {
        self.start <= date && date <= self.end.unwrap_or(self.start)
    }
}

#[derive(Clone)]
enum Selection {
    One(Signal<Option<Date>>),
    Range(Signal<Option<DateRange>>),
}

/// A calendar bound to a signal you own.
///
/// Arrow keys move by day and week, Home and End within the week, Page Up
/// and Page Down by month. Names are in English; change them in `date.rs`.
#[derive(Clone)]
pub struct Calendar {
    selection: Selection,
    today: Date,
    min: Date,
    max: Date,
    week_start: Weekday,
    autofocus: bool,
    on_pick: Option<Rc<dyn Fn(Date)>>,
}

/// The state one mounted calendar keeps between builds.
#[derive(Clone)]
struct Local {
    /// The day that arrow keys move from. Its month is the one shown.
    cursor: Signal<Date>,
    /// One for each cell, whatever day it shows.
    nodes: Rc<[FocusNode]>,
}

impl Calendar {
    /// How wide it is.
    pub const WIDTH: f32 = CELL * 7.0;

    /// Picks one date. `today` is marked, and its month is shown when
    /// nothing is selected.
    #[must_use]
    pub fn new(selected: Signal<Option<Date>>, today: Date) -> Self {
        Self::with(Selection::One(selected), today)
    }

    /// Picks a first and a last day.
    #[must_use]
    pub fn range(selected: Signal<Option<DateRange>>, today: Date) -> Self {
        Self::with(Selection::Range(selected), today)
    }

    const fn with(selection: Selection, today: Date) -> Self {
        Self {
            selection,
            today,
            min: Date::MIN,
            max: Date::MAX,
            week_start: Weekday::Monday,
            autofocus: false,
            on_pick: None,
        }
    }

    /// The earliest day that can be picked.
    #[must_use]
    pub const fn min(mut self, min: Date) -> Self {
        self.min = min;
        self
    }

    /// The latest day that can be picked.
    #[must_use]
    pub const fn max(mut self, max: Date) -> Self {
        self.max = max;
        self
    }

    /// The first day of each row. Defaults to Monday.
    #[must_use]
    pub const fn week_start(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    /// Focuses the selected day, or today, when the calendar appears.
    #[must_use]
    pub const fn autofocus(mut self, autofocus: bool) -> Self {
        self.autofocus = autofocus;
        self
    }

    /// Called with each day the user picks.
    #[must_use]
    pub fn on_pick(mut self, callback: impl Fn(Date) + 'static) -> Self {
        self.on_pick = Some(Rc::new(callback));
        self
    }

    /// `date`, or the nearest day that can be picked.
    fn allowed(&self, date: Date) -> Date {
        date.min(self.max).max(self.min)
    }

    fn first_shown(&self, cursor: Date) -> Date {
        let first = cursor.first_of_month();
        let before = first.weekday().days_since(self.week_start);
        first.add_days(-i32::from(before))
    }

    fn initial(&self) -> Date {
        let selected = match &self.selection {
            Selection::One(selected) => selected.get_untracked(),
            Selection::Range(selected) => selected.get_untracked().map(|range| range.start),
        };
        self.allowed(selected.unwrap_or(self.today))
    }

    /// Whether `date` is selected, and whether it is an end of the selection.
    fn selected(&self, date: Date) -> (bool, bool) {
        match &self.selection {
            Selection::One(selected) => {
                let selected = selected.get() == Some(date);
                (selected, selected)
            }
            Selection::Range(selected) => selected.get().map_or((false, false), |range| {
                let end = date == range.start || Some(date) == range.end;
                (range.contains(date), end)
            }),
        }
    }

    fn pick(&self, local: &Local, date: Date) {
        local.cursor.set(date);
        match &self.selection {
            Selection::One(selected) => {
                selected.set(Some(date));
            }
            Selection::Range(selected) => {
                let range = DateRange::pick(selected.get_untracked(), date);
                selected.set(Some(range));
            }
        }
        self.focus(local, date);
        if let Some(on_pick) = &self.on_pick {
            on_pick(date);
        }
    }

    /// Focuses the cell that shows `cursor` once its month is built.
    fn focus(&self, local: &Local, cursor: Date) {
        let before = cursor
            .first_of_month()
            .weekday()
            .days_since(self.week_start);
        if let Some(node) = local.nodes.get(usize::from(before + cursor.day() - 1)) {
            // The cell may still show a day that cannot be picked.
            node.set_can_request_focus(true);
            node.request_focus();
        }
    }

    fn on_key(&self, local: &Local, date: Date, text: TextDirection, code: Code) -> bool {
        let forward = if text == TextDirection::Rtl { -1 } else { 1 };
        let in_week = i32::from(date.weekday().days_since(self.week_start));
        let next = match code {
            Code::ArrowRight => date.add_days(forward),
            Code::ArrowLeft => date.add_days(-forward),
            Code::ArrowDown => date.add_days(7),
            Code::ArrowUp => date.add_days(-7),
            Code::Home => date.add_days(-in_week),
            Code::End => date.add_days(6 - in_week),
            Code::PageDown => date.add_months(1),
            Code::PageUp => date.add_months(-1),
            _ => return false,
        };
        let next = self.allowed(next);
        local.cursor.set(next);
        self.focus(local, next);
        true
    }

    fn day(&self, local: &Local, index: usize, date: Date, text: TextDirection) -> Widget {
        let cursor = local.cursor.get();
        let (selected, end) = self.selected(date);
        let look = DayLook {
            day: date.day(),
            selected,
            end,
            today: date == self.today,
            outside: date.month() != cursor.month(),
        };
        let (key, key_local) = (self.clone(), local.clone());
        let (press, press_local) = (self.clone(), local.clone());
        let label = if look.today {
            format!("{}, today", date.long())
        } else {
            date.long()
        };
        Pressable::new(label, move |theme, state| look.draw(theme, state))
            .enabled(self.allowed(date) == date)
            .focus_node(local.nodes[index].clone())
            .skip_traversal(date != cursor)
            .semantics(move |semantics| semantics.selected(selected))
            .on_key(move |event| key.on_key(&key_local, date, text, event.code))
            .on_press(move || press.pick(&press_local, date))
            .into()
    }

    /// The month's name between buttons for the months next to it.
    fn heading(&self, local: &Local, theme: &Theme, text: TextDirection) -> Widget {
        let cursor = local.cursor.get();
        let turn = |label: &str, months: i32| {
            let shown = cursor.first_of_month().add_months(months);
            let possible = shown != cursor.first_of_month()
                && shown.last_of_month() >= self.min
                && shown <= self.max;
            let left = (months < 0) == (text == TextDirection::Ltr);
            let (signal, next) = (
                local.cursor.clone(),
                self.allowed(cursor.add_months(months)),
            );
            Button::icon(label, move |color| {
                let quarters = if left { 1 } else { 3 };
                RotatedBox::new(quarters, icon(Glyph::ChevronDown, 16.0, color)).into()
            })
            .variant(ButtonVariant::Ghost)
            .enabled(possible)
            .on_press(move || {
                signal.set(next);
            })
        };
        let name = Text::new(format!("{} {}", cursor.month_name(), cursor.year()))
            .style(Theme::label(theme.foreground));
        Row::new([
            Widget::from(turn("Previous month", -1)),
            Semantics::new(name).live_region(true).into(),
            turn("Next month", 1).into(),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween)
        .into()
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let first = self.first_shown(local.cursor.get());
        let names = (0..7).map(|offset| {
            let name = first.add_days(offset).weekday().name();
            let short: String = name.chars().take(2).collect();
            SizedBox::new().width(CELL).child(Center::new(
                Text::new(short).style(Theme::small(theme.muted_foreground)),
            ))
        });
        let names = Row::new(names).main_axis_size(MainAxisSize::Min);
        let mut rows: Vec<Widget> = vec![
            self.heading(local, &theme, text),
            SizedBox::new()
                .height(24.0)
                .child(ExcludeSemantics::new(names))
                .into(),
        ];
        let mut days = first;
        for week in 0..CELLS / 7 {
            let cells: Vec<Widget> = (0..7)
                .map(|column| {
                    let cell = self.day(local, week * 7 + column, days, text);
                    days = days.add_days(1);
                    cell
                })
                .collect();
            rows.push(Row::new(cells).main_axis_size(MainAxisSize::Min).into());
        }
        SizedBox::new()
            .width(Self::WIDTH)
            .child(
                Column::new(rows)
                    .main_axis_size(MainAxisSize::Min)
                    .spacing(2.0),
            )
            .into()
    }
}

/// How a day is drawn.
#[derive(Clone, Copy)]
struct DayLook {
    day: u8,
    selected: bool,
    /// The first or last selected day.
    end: bool,
    today: bool,
    /// Whether it is in the month before or after the one shown.
    outside: bool,
}

impl DayLook {
    fn draw(self, theme: &Theme, state: Interaction) -> Widget {
        let (fill, content) = if self.end {
            (theme.primary, theme.primary_foreground)
        } else if self.selected || state.hovered {
            (theme.accent, theme.accent_foreground)
        } else if self.outside {
            (Color::TRANSPARENT, theme.muted_foreground)
        } else {
            (Color::TRANSPARENT, theme.foreground)
        };
        let outline = if self.today {
            theme.ring
        } else {
            Color::TRANSPARENT
        };
        let cell = Container::new()
            .width(CELL)
            .height(CELL)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border(Border::new(1.0, outline))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new(self.day.to_string()).style(Theme::text(content)));
        Opacity::new(if state.enabled { 1.0 } else { 0.4 }, cell).into()
    }
}

impl From<Calendar> for Widget {
    fn from(value: Calendar) -> Self {
        let start = value.clone();
        Self::with_mounted_value_and_deactivate(
            move || {
                let cursor = start.initial();
                let local = Local {
                    cursor: Signal::new(cursor),
                    nodes: (0..CELLS).map(|_| FocusNode::new()).collect(),
                };
                if start.autofocus {
                    start.focus(&local, cursor);
                }
                local
            },
            move |local, context| value.build(local, context),
            |_| {},
        )
    }
}
```
