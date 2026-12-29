# Date selector

Picks a time to filter by: a day, a month, a quarter, half a year or a year, and before, in, after or between them.

```sh
cargo incular add reui/date_selector
```

- Works with incular 0.1.6
- Also adds: calendar, date, pressable, roving, roving_group, scroll_area, theme

## Usage

```rust
use crate::ui::{
    date::Date, reui::date_selector::{DateRule, DateSelector, Span, Unit, When},
};
use incular::prelude::*;

fn sample(when: When, unit: Unit, from: (u16, u8, u8), to: Option<(u16, u8, u8)>) -> Widget {
    let span = |(year, month, day)| Date::new(year, month, day).map(|date| Span::of(unit, date));
    let Some(today) = Date::new(2026, 5, 20) else {
        return SizedBox::shrink().into();
    };
    let rule = DateRule {
        when,
        unit,
        from: span(from),
        to: to.and_then(span),
    };
    DateSelector::new(Signal::new(rule), today).into()
}

pub fn preview() -> Widget {
    sample(When::Between, Unit::Day, (2026, 5, 11), Some((2026, 5, 15)))
}
```

## Examples

### Quarters

```rust
use crate::ui::{
    date::Date, reui::date_selector::{DateRule, DateSelector, Span, Unit, When},
};
use incular::prelude::*;

fn sample(when: When, unit: Unit, from: (u16, u8, u8), to: Option<(u16, u8, u8)>) -> Widget {
    let span = |(year, month, day)| Date::new(year, month, day).map(|date| Span::of(unit, date));
    let Some(today) = Date::new(2026, 5, 20) else {
        return SizedBox::shrink().into();
    };
    let rule = DateRule {
        when,
        unit,
        from: span(from),
        to: to.and_then(span),
    };
    DateSelector::new(Signal::new(rule), today).into()
}

pub fn quarters() -> Widget {
    sample(When::After, Unit::Quarter, (2026, 1, 1), None)
}
```

### Months

```rust
use crate::ui::{
    date::Date, reui::date_selector::{DateRule, DateSelector, Span, Unit, When},
};
use incular::prelude::*;

fn sample(when: When, unit: Unit, from: (u16, u8, u8), to: Option<(u16, u8, u8)>) -> Widget {
    let span = |(year, month, day)| Date::new(year, month, day).map(|date| Span::of(unit, date));
    let Some(today) = Date::new(2026, 5, 20) else {
        return SizedBox::shrink().into();
    };
    let rule = DateRule {
        when,
        unit,
        from: span(from),
        to: to.and_then(span),
    };
    DateSelector::new(Signal::new(rule), today).into()
}

pub fn months() -> Widget {
    sample(When::Between, Unit::Month, (2026, 2, 1), Some((2026, 4, 1)))
}
```

## ui/reui/date_selector.rs

```rust
//! Picks a time to filter by: a day, a month, a quarter, half a year or a
//! year, and before, in, after or between them.

use super::super::{
    calendar::{Calendar, DateRange},
    date::Date,
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

/// How long what is picked is.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Unit {
    #[default]
    Day,
    Month,
    Quarter,
    HalfYear,
    Year,
}

impl Unit {
    pub const ALL: [Self; 5] = [
        Self::Day,
        Self::Month,
        Self::Quarter,
        Self::HalfYear,
        Self::Year,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Day => "Day",
            Self::Month => "Month",
            Self::Quarter => "Quarter",
            Self::HalfYear => "Half-year",
            Self::Year => "Year",
        }
    }

    const fn months(self) -> u8 {
        match self {
            Self::Day => 0,
            Self::Month => 1,
            Self::Quarter => 3,
            Self::HalfYear => 6,
            Self::Year => 12,
        }
    }
}

/// A day, month, quarter, half-year or year.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    unit: Unit,
    first: Date,
}

impl Span {
    /// The one that `date` is in.
    #[must_use]
    pub fn of(unit: Unit, date: Date) -> Self {
        let first = if unit == Unit::Day {
            date
        } else {
            let start = date.first_of_month();
            let into = (date.month() - 1) % unit.months();
            start.add_months(-i32::from(into))
        };
        Self { unit, first }
    }

    #[must_use]
    pub const fn first(self) -> Date {
        self.first
    }

    #[must_use]
    pub fn last(self) -> Date {
        if self.unit == Unit::Day {
            self.first
        } else {
            let months = i32::from(self.unit.months());
            self.first.add_months(months - 1).last_of_month()
        }
    }

    /// Without its year, such as `Q2`.
    fn short(self) -> String {
        let month = self.first.month();
        match self.unit {
            Unit::Day => self.first.long(),
            Unit::Month => self.first.month_name().chars().take(3).collect(),
            Unit::Quarter => format!("Q{}", (month - 1) / 3 + 1),
            Unit::HalfYear => format!("H{}", (month - 1) / 6 + 1),
            Unit::Year => self.first.year().to_string(),
        }
    }

    /// Such as `Q2 2026`.
    #[must_use]
    pub fn name(self) -> String {
        match self.unit {
            Unit::Day | Unit::Year => self.short(),
            Unit::Month => format!("{} {}", self.first.month_name(), self.first.year()),
            Unit::Quarter | Unit::HalfYear => format!("{} {}", self.short(), self.first.year()),
        }
    }
}

/// Which side of what is picked counts.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum When {
    #[default]
    In,
    Before,
    After,
    Between,
}

/// What people picked.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct DateRule {
    pub when: When,
    pub unit: Unit,
    pub from: Option<Span>,
    /// The end, for `Between`.
    pub to: Option<Span>,
}

impl DateRule {
    /// Whether `date` fits. Every date does while nothing is picked.
    #[must_use]
    pub fn fits(&self, date: Date) -> bool {
        let Some(from) = self.from else {
            return true;
        };
        match self.when {
            When::In => (from.first()..=from.last()).contains(&date),
            When::Before => date < from.first(),
            When::After => date > from.last(),
            When::Between => (from.first()..=self.to.unwrap_or(from).last()).contains(&date),
        }
    }

    /// In words, such as `Before Q2 2026`.
    #[must_use]
    pub fn say(&self) -> Option<String> {
        let from = self.from?.name();
        Some(match (self.when, self.to) {
            (When::Before, _) => format!("Before {from}"),
            (When::After, _) => format!("After {from}"),
            (When::Between, Some(to)) => format!("{from} – {}", to.name()),
            (When::Between, None) => format!("From {from}"),
            (When::In, _) => from,
        })
    }

    /// A second pick for `Between` is the end, unless it is earlier.
    fn pick(&mut self, span: Span) {
        let ends = self.when == When::Between
            && self.to.is_none()
            && self.from.is_some_and(|from| from.first() <= span.first());
        if ends {
            self.to = Some(span);
        } else {
            self.from = Some(span);
            self.to = None;
        }
    }

    fn holds(&self, span: Span) -> bool {
        self.from.is_some_and(|from| {
            let to = self.to.unwrap_or(from);
            from.first() <= span.first() && span.last() <= to.last()
        })
    }
}

/// The rule is a signal you own.
#[derive(Clone)]
pub struct DateSelector {
    rule: Signal<DateRule>,
    today: Date,
    years: (u16, u16),
}

impl DateSelector {
    /// It offers the ten years up to this one; `years` changes that.
    #[must_use]
    pub fn new(rule: Signal<DateRule>, today: Date) -> Self {
        let year = today.year();
        Self {
            rule,
            today,
            years: (year.saturating_sub(9).max(1), year),
        }
    }

    /// The first and the last one to pick months, quarters and years from.
    #[must_use]
    pub const fn years(mut self, first: u16, last: u16) -> Self {
        self.years = (first, last);
        self
    }

    fn day(&self) -> Widget {
        let rule = self.rule.get();
        let signal = self.rule.clone();
        let pick = move |date| signal.update(|rule| rule.pick(Span::of(Unit::Day, date)));
        // The calendar shows what the rule says, which others may change too.
        let day = |span: Option<Span>| span.filter(|span| span.unit == Unit::Day);
        let first = day(rule.from).map(Span::first);
        let calendar = if rule.when == When::Between {
            let range = first.map(|start| DateRange {
                start,
                end: day(rule.to).map(Span::first),
            });
            Calendar::range(Signal::new(range), self.today)
        } else {
            Calendar::new(Signal::new(first), self.today)
        };
        calendar.on_pick(pick).into()
    }

    fn option(&self, span: Span, on: bool, wide: bool) -> Widget {
        let signal = self.rule.clone();
        let button = Pressable::new(span.name(), move |theme, state| {
            let (back, ink) = if on {
                (theme.primary, theme.primary_foreground)
            } else if state.hovered {
                (theme.accent, theme.accent_foreground)
            } else {
                (theme.background, theme.foreground)
            };
            let text = Text::new(span.short()).style(Theme::label(ink));
            Container::new()
                .height(36.0)
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(back)
                        .border(Border::new(
                            1.0,
                            if on { theme.primary } else { theme.border },
                        ))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(text)
                .into()
        })
        .semantics(move |semantics| semantics.toggled(on))
        .on_press(move || signal.update(|rule| rule.pick(span)));
        if wide {
            button.into()
        } else {
            Expanded::new(button).into()
        }
    }

    /// The parts of each year, the latest year first.
    fn grid(&self, unit: Unit, theme: &Theme) -> Widget {
        let rule = self.rule.get();
        let (first, last) = self.years;
        let years = (first..=last).rev();
        let years = years.filter_map(|year| Some((year, Date::new(year, 1, 1)?)));
        let years: Vec<Widget> = years
            .map(|(year, start)| {
                let spans: Vec<Span> = (0..12 / unit.months())
                    .map(|part| start.add_months(i32::from(part * unit.months())))
                    .map(|date| Span::of(unit, date))
                    .collect();
                if unit == Unit::Year {
                    let one = Span::of(unit, start);
                    return self.option(one, rule.holds(one), true);
                }
                let across = match unit {
                    Unit::Month => 3,
                    Unit::Quarter => 4,
                    _ => 2,
                };
                let rows = spans.chunks(across).map(|row| {
                    let row = row
                        .iter()
                        .map(|span| self.option(*span, rule.holds(*span), false));
                    Row::new(row).spacing(6.0).into()
                });
                let name = Text::new(year.to_string()).style(Theme::small(theme.muted_foreground));
                let mut parts: Vec<Widget> = vec![name.into()];
                parts.extend(rows);
                Column::new(parts)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(6.0)
                    .into()
            })
            .collect();
        let years = Column::new(years)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(if unit == Unit::Year { 6.0 } else { 16.0 });
        // Room for the ring around what has focus, and for the scrollbar.
        let years = Padding::new(EdgeInsets::only(3.0, 3.0, 12.0, 3.0), years);
        SizedBox::new()
            .width(f32::INFINITY)
            .height(300.0)
            .child(ScrollArea::new(years))
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let rule = self.rule.get();
        let whens = [
            (When::In, "In"),
            (When::Before, "Before"),
            (When::After, "After"),
            (When::Between, "Between"),
        ];
        let when = choice(
            "Which dates",
            &whens,
            rule.when,
            &self.rule,
            |rule, when| {
                rule.when = when;
                rule.to = None;
            },
        );
        let units = Unit::ALL.map(|unit| (unit, unit.name()));
        let unit = choice("How long", &units, rule.unit, &self.rule, |rule, unit| {
            rule.unit = unit;
            rule.from = None;
            rule.to = None;
        });
        let (said, color) = rule.say().map_or_else(
            || ("Nothing picked".to_string(), theme.muted_foreground),
            |said| (said, theme.foreground),
        );
        let said = Text::new(said).style(Theme::label(color));
        let said = Semantics::new(said).live_region(true);
        let below = if rule.unit == Unit::Day {
            self.day()
        } else {
            self.grid(rule.unit, theme)
        };
        let parts = Column::new([when, unit, said.into(), below])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0);
        SizedBox::new().width(380.0).child(parts).into()
    }
}

/// A row of buttons of which one is always on.
fn choice<T: Copy + PartialEq + 'static>(
    label: &str,
    items: &[(T, &'static str)],
    on: T,
    rule: &Signal<DateRule>,
    change: fn(&mut DateRule, T),
) -> Widget {
    let selected = items.iter().position(|(value, _)| *value == on);
    let choices = items.iter().map(|(value, name)| {
        let (rule, value, name) = (rule.clone(), *value, *name);
        Choice {
            enabled: true,
            control: Rc::new(move |on| pill(name, on)),
            on_select: Rc::new(move || rule.update(|rule| change(rule, value))),
        }
    });
    let row = |controls: Vec<Widget>| Wrap::new(controls).spacing(4.0).run_spacing(4.0).into();
    Semantics::new(RovingGroup::new(
        Direction::Horizontal,
        choices,
        selected,
        row,
    ))
    .role(SemanticRole::RadioGroup)
    .label(label.to_string())
    .container(true)
    .explicit_child_nodes(true)
    .into()
}

fn pill(name: &'static str, on: bool) -> Pressable {
    Pressable::new(name, move |theme, state| {
        let (back, ink) = if on {
            (theme.primary, theme.primary_foreground)
        } else if state.hovered {
            (theme.accent, theme.accent_foreground)
        } else {
            (theme.muted, theme.muted_foreground)
        };
        Container::new()
            .padding(EdgeInsets::symmetric(12.0, 6.0))
            .decoration(
                BoxDecoration::new()
                    .color(back)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new(name).style(Theme::label(ink)))
            .into()
    })
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(on))
}

impl From<DateSelector> for Widget {
    fn from(value: DateSelector) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from ReUI, <https://github.com/keenthemes/reui>, under the MIT License:
//
// Copyright (c) 2025 Keenthemes Inc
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
