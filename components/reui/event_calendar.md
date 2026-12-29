# Event calendar

A month of events. Days with more events than fit list them all in a popover.

```sh
cargo incular add reui/event_calendar
```

- Works with incular 0.1.6
- Also adds: button, date, icon, popover, pressable, theme

## Usage

```rust
use crate::ui::{
    date::Date, reui::event_calendar::{Event, EventCalendar},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let today = Date::new(2026, 6, 17).unwrap_or(Date::MIN);
    let day = |days| today.add_days(days);
    let (blue, green, orange) = (hex(0x25_63_eb), hex(0x16_a3_4a), hex(0xea_58_0c));
    let events = [
        Event::new("Conference", day(-9), blue).until(day(-6)),
        Event::new("Stand-up", day(0), green),
        Event::new("Design review", day(0), orange),
        Event::new("Lunch with Sam", day(0), blue),
        Event::new("Release", day(0), green),
        Event::new("Retrospective", day(2), orange),
        Event::new("Holiday", day(6), green).until(day(9)),
    ];
    let calendar = EventCalendar::new(Signal::new(today), today, events, |_event| {
        // Show the event here.
    });
    SizedBox::new().width(760.0).child(calendar).into()
}
```

## ui/reui/event_calendar.rs

```rust
//! A month of events. Days with more events than fit list them all in a
//! popover.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    date::{Date, Weekday},
    icon::{Glyph, icon},
    popover::Popover,
    pressable::Pressable,
    theme::{Theme, mix},
};
use incular::{
    prelude::*,
    widgets::{BuildContext, ExcludeSemantics},
};
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Event {
    title: String,
    first: Date,
    last: Date,
    color: Color,
}

impl Event {
    /// An event on one day.
    #[must_use]
    pub fn new(title: impl Into<String>, day: Date, color: Color) -> Self {
        Self {
            title: title.into(),
            first: day,
            last: day,
            color,
        }
    }

    /// Makes it last until `day`.
    #[must_use]
    pub fn until(mut self, day: Date) -> Self {
        self.last = day.max(self.first);
        self
    }

    /// The title and the days, to be read out.
    fn name(&self) -> String {
        if self.first == self.last {
            format!("{}, {}", self.title, self.first.long())
        } else {
            let (first, last) = (self.first.long(), self.last.long());
            format!("{}, {first} to {last}", self.title)
        }
    }

    fn draw(&self, theme: &Theme, hovered: bool) -> Widget {
        let tint = if hovered { 35 } else { 20 };
        let title = Text::new(self.title.clone())
            .style(Theme::small(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        ClipRRect::new(
            4.0,
            Container::new()
                .height(24.0)
                .color(mix(theme.background, self.color, tint))
                .child(
                    Row::new([
                        Widget::from(Container::new().width(3.0).height(24.0).color(self.color)),
                        Expanded::new(title).into(),
                    ])
                    .spacing(5.0),
                ),
        )
        .into()
    }
}

/// The month it shows is a signal you own: that of any day in it.
#[derive(Clone)]
pub struct EventCalendar {
    month: Signal<Date>,
    today: Date,
    events: Rc<[Event]>,
    week_start: Weekday,
    on_open: Rc<dyn Fn(usize)>,
}

impl EventCalendar {
    /// How many rows of events a day has room for.
    const ROWS: usize = 3;
    const DAY: f32 = 112.0;

    /// `on_open` gets the place in `events` of the one that was pressed.
    #[must_use]
    pub fn new(
        month: Signal<Date>,
        today: Date,
        events: impl IntoIterator<Item = Event>,
        on_open: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            month,
            today,
            events: events.into_iter().collect(),
            week_start: Weekday::Monday,
            on_open: Rc::new(on_open),
        }
    }

    #[must_use]
    pub const fn week_start(mut self, day: Weekday) -> Self {
        self.week_start = day;
        self
    }

    fn on(&self, day: Date) -> Vec<usize> {
        let mut events: Vec<usize> = (0..self.events.len())
            .filter(|index| (self.events[*index].first..=self.events[*index].last).contains(&day))
            .collect();
        // Those that go on from the day before come first.
        events.sort_by_key(|index| (self.events[*index].first, *index));
        events
    }

    fn event(&self, index: usize, skip: bool, after: impl Fn() + 'static) -> Widget {
        let (event, on_open) = (self.events[index].clone(), self.on_open.clone());
        Pressable::new(event.name(), move |theme, state| {
            event.draw(theme, state.hovered)
        })
        .radius(4.0)
        .skip_traversal(skip)
        .on_press(move || {
            after();
            on_open(index);
        })
        .into()
    }

    /// A button that lists every event of `day`.
    fn more(&self, day: Date, events: &[usize], hidden: usize) -> Widget {
        let (this, events): (_, Rc<[usize]>) = (self.clone(), events.into());
        let trigger = Button::icon(format!("{hidden} more events"), move |color| {
            Text::new(format!("+{hidden}"))
                .style(Theme::small(color))
                .into()
        })
        .variant(ButtonVariant::Ghost);
        let popover = Popover::new(trigger, move |context, popover| {
            let title =
                Text::new(day.long()).style(Theme::label(Theme::of(context).popover_foreground));
            let mut rows = vec![Widget::from(title)];
            rows.extend(events.iter().map(|index| {
                let popover = popover.clone();
                this.event(*index, false, move || popover.close())
            }));
            SizedBox::new()
                .width(200.0)
                .child(
                    Column::new(rows)
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Stretch)
                        .spacing(6.0),
                )
                .into()
        });
        SizedBox::new().height(24.0).child(popover).into()
    }

    fn day(&self, day: Date, first_shown: Date, theme: &Theme) -> Widget {
        let month = self.month.get();
        let outside = day.first_of_month() != month.first_of_month();
        let (fill, color) = if day == self.today {
            (theme.primary, theme.primary_foreground)
        } else if outside {
            (Color::TRANSPARENT, theme.muted_foreground)
        } else {
            (Color::TRANSPARENT, theme.foreground)
        };
        let number = Container::new()
            .width(22.0)
            .height(22.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(fill)
                    .border_radius(BorderRadius::circular(11.0)),
            )
            .child(Text::new(day.day().to_string()).style(Theme::small(color)));
        let number = Align::new(
            AlignmentDirectional::CENTER_START,
            ExcludeSemantics::new(number),
        )
        .height_factor(1.0);
        let events = self.on(day);
        let shown = if events.len() > Self::ROWS {
            Self::ROWS - 1
        } else {
            events.len()
        };
        let mut rows = vec![Widget::from(number)];
        rows.extend(events[..shown].iter().map(|index| {
            // Tab stops once at an event, on the first day that shows it.
            let again = self.events[*index].first < day && day != first_shown;
            self.event(*index, again, || {})
        }));
        if shown < events.len() {
            rows.push(self.more(day, &events, events.len() - shown));
        }
        let cell = Container::new()
            .height(Self::DAY)
            .padding(EdgeInsets::all(4.0))
            .decoration(BoxDecoration::new().color(if outside {
                theme.muted
            } else {
                theme.background
            }))
            .child(
                Column::new(rows)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(2.0),
            );
        let name = if day == self.today {
            format!("{}, today", day.long())
        } else {
            day.long()
        };
        Semantics::new(cell)
            .role(SemanticRole::Group)
            .label(name)
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn head(&self, theme: &Theme, text: TextDirection) -> Widget {
        let month = self.month.get();
        let turn = |label: &str, months: i32| {
            let (signal, next) = (
                self.month.clone(),
                month.first_of_month().add_months(months),
            );
            let left = (months < 0) == (text == TextDirection::Ltr);
            let glyph = if left {
                Glyph::ChevronLeft
            } else {
                Glyph::ChevronRight
            };
            Button::icon(label, move |color| icon(glyph, 16.0, color))
                .variant(ButtonVariant::Ghost)
                .on_press(move || {
                    signal.set(next);
                })
        };
        let title = Text::new(format!("{} {}", month.month_name(), month.year()))
            .style(Theme::label(theme.foreground));
        let (signal, today) = (self.month.clone(), self.today);
        let now = Button::new("Today")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || {
                signal.set(today);
            });
        Row::new([
            Widget::from(Expanded::new(Semantics::new(title).live_region(true))),
            now.into(),
            turn("Previous month", -1).into(),
            turn("Next month", 1).into(),
        ])
        .spacing(4.0)
        .into()
    }

    fn build(&self, context: &BuildContext<'_>) -> Widget {
        let theme = Theme::of(context);
        let text = Directionality::maybe_of(context).unwrap_or_default();
        let first = self.month.get().first_of_month();
        let start = first.add_days(-i32::from(first.weekday().days_since(self.week_start)));
        let weeks = start.days_until(first.last_of_month()) / 7 + 1;
        let names = (0..7).map(|day| {
            let name = start.add_days(day).weekday().name();
            let name = Text::new(name.chars().take(3).collect::<String>())
                .style(Theme::small(theme.muted_foreground));
            Expanded::new(Center::new(ExcludeSemantics::new(name)))
        });
        let names = Container::new()
            .height(28.0)
            .color(theme.background)
            .child(Row::new(names));
        let mut rows = vec![Widget::from(names)];
        rows.extend((0..weeks).map(|week| {
            let days = (0..7).map(|day| {
                let day = start.add_days(week * 7 + day);
                Expanded::new(self.day(day, start, &theme))
            });
            Row::new(days).spacing(1.0).into()
        }));
        // The gaps between the days show the colour behind them.
        let grid = Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(1.0);
        let grid = Container::new()
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(ClipRRect::new(
                theme.radius,
                ColoredBox::new(theme.border, grid),
            ));
        Column::new([self.head(&theme, text), grid.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(8.0)
            .into()
    }
}

impl From<EventCalendar> for Widget {
    fn from(value: EventCalendar) -> Self {
        Builder::new(move |context| value.build(context)).into()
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
