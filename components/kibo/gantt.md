# Gantt

A roadmap: move things in time by dragging them, or their ends.

```sh
cargo incular add kibo/gantt
```

- Works with incular 0.1.6
- Also adds: date, drawing, pressable, scroll_area, theme

## Usage

```rust
use crate::ui::{
    date::Date, kibo::gantt::{Gantt, GanttItem},
    theme::hex,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    roadmap().into()
}

fn roadmap() -> Gantt {
    let day = |month, day| Date::new(2026, month, day).unwrap_or(Date::MIN);
    let (blue, orange, green) = (hex(0x25_7d_e0), hex(0xf0_72_1c), hex(0x10_a3_6b));
    let items = vec![
        GanttItem::new("App", "Offline maps", day(3, 2), day(3, 20), blue),
        GanttItem::new("App", "Share a route", day(3, 16), day(4, 10), orange),
        GanttItem::new("App", "Voice guide", day(4, 6), day(5, 8), blue),
        GanttItem::new("Server", "Faster search", day(3, 9), day(3, 27), green),
        GanttItem::new("Server", "Backups", day(3, 30), day(4, 17), orange),
    ];
    Gantt::new("Roadmap", Signal::new(items))
        .names(180.0)
        .markers([(day(3, 18), "Today")])
}
```

## Examples

### Days

```rust
use crate::ui::{
    date::Date, kibo::gantt::{Gantt, GanttItem, GanttRange},
    theme::hex,
};
use incular::prelude::*;

pub fn days() -> Widget {
    roadmap().range(GanttRange::Days).into()
}

fn roadmap() -> Gantt {
    let day = |month, day| Date::new(2026, month, day).unwrap_or(Date::MIN);
    let (blue, orange, green) = (hex(0x25_7d_e0), hex(0xf0_72_1c), hex(0x10_a3_6b));
    let items = vec![
        GanttItem::new("App", "Offline maps", day(3, 2), day(3, 20), blue),
        GanttItem::new("App", "Share a route", day(3, 16), day(4, 10), orange),
        GanttItem::new("App", "Voice guide", day(4, 6), day(5, 8), blue),
        GanttItem::new("Server", "Faster search", day(3, 9), day(3, 27), green),
        GanttItem::new("Server", "Backups", day(3, 30), day(4, 17), orange),
    ];
    Gantt::new("Roadmap", Signal::new(items))
        .names(180.0)
        .markers([(day(3, 18), "Today")])
}
```

### Quarters

```rust
use crate::ui::{
    date::Date, kibo::gantt::{Gantt, GanttItem, GanttRange},
    theme::hex,
};
use incular::prelude::*;

pub fn quarters() -> Widget {
    roadmap().range(GanttRange::Quarters).into()
}

fn roadmap() -> Gantt {
    let day = |month, day| Date::new(2026, month, day).unwrap_or(Date::MIN);
    let (blue, orange, green) = (hex(0x25_7d_e0), hex(0xf0_72_1c), hex(0x10_a3_6b));
    let items = vec![
        GanttItem::new("App", "Offline maps", day(3, 2), day(3, 20), blue),
        GanttItem::new("App", "Share a route", day(3, 16), day(4, 10), orange),
        GanttItem::new("App", "Voice guide", day(4, 6), day(5, 8), blue),
        GanttItem::new("Server", "Faster search", day(3, 9), day(3, 27), green),
        GanttItem::new("Server", "Backups", day(3, 30), day(4, 17), orange),
    ];
    Gantt::new("Roadmap", Signal::new(items))
        .names(180.0)
        .markers([(day(3, 18), "Today")])
}
```

## ui/kibo/gantt.rs

```rust
//! A roadmap: move things in time by dragging them, or their ends.

use super::super::{
    date::{Date, Weekday},
    drawing::{fade, filling, stroke},
    pressable::Pressable,
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{ExcludeSemantics, HitTestBehavior},
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// One thing on a [`Gantt`], from its first to its last day.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GanttItem {
    pub name: String,
    pub first: Date,
    pub last: Date,
    pub color: Color,
    /// Items of the same group stand together under its name.
    pub group: String,
}

impl GanttItem {
    /// The days may be given in either order.
    #[must_use]
    pub fn new(
        group: impl Into<String>,
        name: impl Into<String>,
        first: Date,
        last: Date,
        color: Color,
    ) -> Self {
        Self {
            name: name.into(),
            first: first.min(last),
            last: last.max(first),
            color,
            group: group.into(),
        }
    }

    /// Both ends move by some days, but not past each other.
    fn moved(&mut self, part: GanttPart, days: i32) {
        match part {
            GanttPart::Whole => {
                self.first = self.first.add_days(days);
                self.last = self.last.add_days(days);
            }
            GanttPart::Start => self.first = self.first.add_days(days).min(self.last),
            GanttPart::End => self.last = self.last.add_days(days).max(self.first),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum GanttPart {
    Whole,
    Start,
    End,
}

/// How much time fits on the screen.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum GanttRange {
    Days,
    #[default]
    Months,
    Quarters,
}

impl GanttRange {
    /// The width of a day.
    const fn day(self) -> f32 {
        match self {
            Self::Days => 40.0,
            Self::Months => 8.0,
            Self::Quarters => 3.0,
        }
    }
}

const ROW: f32 = 40.0;
const HEADER: f32 = 56.0;

/// The items are a signal you own. It scrolls sideways through all of their
/// months.
///
/// With the keyboard, the left and right arrows move an item by a day, with
/// Shift only its end.
#[derive(Clone)]
pub struct Gantt {
    label: String,
    items: Signal<Vec<GanttItem>>,
    range: GanttRange,
    markers: Rc<[(Date, String)]>,
    names: f32,
}

impl Gantt {
    /// `label` names the plan for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, items: Signal<Vec<GanttItem>>) -> Self {
        Self {
            label: label.into(),
            items,
            range: GanttRange::Months,
            markers: [].into(),
            names: 150.0,
        }
    }

    #[must_use]
    pub const fn range(mut self, range: GanttRange) -> Self {
        self.range = range;
        self
    }

    /// Days with a line and a name, such as today.
    #[must_use]
    pub fn markers(mut self, markers: impl IntoIterator<Item = (Date, impl Into<String>)>) -> Self {
        let markers = markers.into_iter();
        self.markers = markers.map(|(day, name)| (day, name.into())).collect();
        self
    }

    /// The room for the names. Defaults to 150.
    #[must_use]
    pub const fn names(mut self, width: f32) -> Self {
        self.names = width;
        self
    }

    /// The first and the last day that are shown.
    fn span(items: &[GanttItem]) -> (Date, Date) {
        let first = items.iter().map(|item| item.first).min();
        let last = items.iter().map(|item| item.last).max();
        let first = first.unwrap_or(Date::MIN).first_of_month();
        let last = last.unwrap_or(Date::MIN).add_months(1).last_of_month();
        (first, last)
    }

    fn change(&self, place: usize, part: GanttPart, days: i32) {
        if days != 0 {
            self.items.update(|items| {
                if let Some(item) = items.get_mut(place) {
                    item.moved(part, days);
                }
            });
        }
    }

    /// The list on the left, with how long each item takes.
    fn names_of(&self, theme: &Theme, rows: &[Line<'_>]) -> Widget {
        let rows = rows.iter().map(|row| {
            let (name, side, style) = match row {
                Line::Group(name) => (*name, String::new(), Theme::label(theme.foreground)),
                Line::Item(_, item) => {
                    let days = item.first.days_until(item.last) + 1;
                    let days = if days == 1 {
                        "1 day".into()
                    } else {
                        format!("{days} days")
                    };
                    (item.name.as_str(), days, Theme::text(theme.foreground))
                }
            };
            let name = Text::new(name)
                .style(style.font_size(13.0))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            let side = Text::new(side)
                .style(Theme::small(theme.muted_foreground))
                .max_lines(Some(1));
            Container::new()
                .height(ROW)
                .padding(EdgeInsets::symmetric(10.0, 0.0))
                .child(Row::new([Widget::from(Expanded::new(name)), side.into()]).spacing(6.0))
        });
        let rows = Column::new(rows).main_axis_size(MainAxisSize::Min);
        Container::new()
            .width(self.names)
            .padding(EdgeInsets::only(0.0, HEADER, 0.0, 0.0))
            .decoration(BoxDecoration::new().border(Border {
                right: BorderSide::solid(theme.border, 1.0),
                ..Border::default()
            }))
            // The bars say the same, and can be moved.
            .child(ExcludeSemantics::new(rows))
            .into()
    }

    /// One bar, which is dragged as a whole or by one of its ends.
    fn bar(&self, theme: &Theme, place: usize, item: &GanttItem, local: &Local) -> Widget {
        const END: f32 = 10.0;
        let day = self.range.day();
        let (keys, less, more) = (self.clone(), self.clone(), self.clone());
        let (color, colors, name) = (item.color, *theme, item.name.clone());
        let told = format!("{} to {}", item.first.long(), item.last.long());
        let bar = Pressable::new(item.name.clone(), move |_, state| {
            let fill = if state.hovered { 0.34 } else { 0.22 };
            let name = Text::new(name.clone())
                .style(Theme::small(colors.foreground))
                .max_lines(Some(1))
                .overflow(TextOverflow::Ellipsis);
            Container::new()
                .height(ROW - 12.0)
                .padding(EdgeInsets::symmetric(8.0, 0.0))
                .alignment(Alignment::CENTER_LEFT)
                .decoration(
                    BoxDecoration::new()
                        .color(colors.background.lerp_unclamped(color, fill))
                        .border(Border::new(1.0, color))
                        .border_radius(BorderRadius::circular(6.0)),
                )
                .child(name)
                .into()
        })
        .radius(6.0)
        .focus_node(local.focus(place))
        .on_key(move |event| {
            let days = match event.code {
                Code::ArrowLeft => -1,
                Code::ArrowRight => 1,
                _ => return false,
            };
            let end = event.modifiers.contains(Modifiers::SHIFT);
            let part = if end {
                GanttPart::End
            } else {
                GanttPart::Whole
            };
            keys.change(place, part, days);
            true
        })
        .semantics(move |bar| {
            let (less, more) = (less.clone(), more.clone());
            bar.role(SemanticRole::Slider)
                .value(told.clone())
                .on_decrease(move || less.change(place, GanttPart::Whole, -1))
                .on_increase(move || more.change(place, GanttPart::Whole, 1))
        });
        let dragged = |child: Widget, part: GanttPart, cursor: MouseCursor| {
            let (own, start, rest) = (self.clone(), local.rest.clone(), local.rest.clone());
            let focus = local.focus(place);
            let child = GestureDetector::new(child)
                .behavior(HitTestBehavior::Opaque)
                .exclude_from_semantics(true)
                .on_horizontal_drag_down(move |_| {
                    start.set(0.0);
                    focus.request_focus();
                })
                .on_horizontal_drag_update(move |event| {
                    let way = rest.get() + event.delta.x;
                    let days = (way / day).trunc();
                    rest.set(days.mul_add(-day, way));
                    own.change(place, part, whole(days));
                });
            MouseRegion::new(child).cursor(cursor)
        };
        let side = || SizedBox::new().width(END).into();
        let start = dragged(side(), GanttPart::Start, MouseCursor::ResizeHorizontal);
        let end = dragged(side(), GanttPart::End, MouseCursor::ResizeHorizontal);
        Stack::new([
            dragged(bar.into(), GanttPart::Whole, MouseCursor::Grab).into(),
            Positioned::new(start).left(0.0).top(0.0).bottom(0.0).into(),
            Widget::from(Positioned::new(end).right(0.0).top(0.0).bottom(0.0)),
        ])
        .fit(incular::config::StackFit::Passthrough)
        .into()
    }

    /// The names over the days, months or quarters, for each month in view.
    fn header(&self, theme: &Theme, first: Date, last: Date) -> Vec<Widget> {
        let day = self.range.day();
        let mut names = Vec::new();
        let mut name = |text: String, date: Date, top: f32, strong: bool| {
            let color = if strong {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            let text = Text::new(text)
                .style(Theme::small(color))
                .max_lines(Some(1));
            let left = float(first.days_until(date)).mul_add(day, 6.0);
            names.push(Positioned::new(text).left(left).top(top).into());
        };
        let mut month = first;
        while month <= last {
            let start = month == first;
            let short: String = month.month_name().chars().take(3).collect();
            match self.range {
                GanttRange::Days => {
                    let title = format!("{} {}", month.month_name(), month.year());
                    name(title, month, 6.0, true);
                    for date in 0..=month.days_until(month.last_of_month()) {
                        let date = month.add_days(date);
                        name(date.day().to_string(), date, 32.0, false);
                    }
                }
                GanttRange::Months => {
                    if start || month.month() == 1 {
                        name(month.year().to_string(), month, 6.0, true);
                    }
                    name(month.month_name().into(), month, 32.0, false);
                }
                GanttRange::Quarters => {
                    if start || month.month() % 3 == 1 {
                        let quarter = (month.month() - 1) / 3 + 1;
                        name(format!("Q{quarter} {}", month.year()), month, 6.0, true);
                    }
                    name(short, month, 32.0, false);
                }
            }
            month = month.add_months(1);
        }
        names
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let items = self.items.get();
        let (first, last) = Self::span(&items);
        let rows = lines(&items);
        let day = self.range.day();
        let left = |date: Date| float(first.days_until(date)) * day;
        let width = left(last) + day;
        let height = rows.iter().fold(HEADER, |height, _| height + ROW);
        let grid = Grid {
            first,
            days: first.days_until(last) + 1,
            range: self.range,
            line: theme.border,
            weekend: fade(theme.muted, 0.7),
        };
        let mut layers = vec![Positioned::fill(filling(grid, draw)).into()];
        layers.extend(self.header(theme, first, last));
        for (date, name) in self.markers.iter() {
            let place = left(*date) + day / 2.0;
            let line = Container::new().color(theme.foreground);
            let line = Positioned::new(IgnorePointer::new(line))
                .left(place - 0.5)
                .width(1.0)
                .top(HEADER - 4.0)
                .bottom(0.0);
            let name = Container::new()
                .padding(EdgeInsets::symmetric(6.0, 1.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.foreground)
                        .border_radius(BorderRadius::circular(4.0)),
                )
                .child(Text::new(name.clone()).style(Theme::small(theme.background)));
            layers.push(line.into());
            layers.push(Positioned::new(name).left(place).top(HEADER - 4.0).into());
        }
        let mut top = HEADER;
        for row in &rows {
            if let Line::Item(place, item) = row {
                let days = item.first.days_until(item.last) + 1;
                let bar = Positioned::new(self.bar(theme, *place, item, local))
                    .left(left(item.first))
                    .top(top + 6.0)
                    .width((float(days) * day).max(24.0));
                layers.push(bar.into());
            }
            top += ROW;
        }
        let plan = SizedBox::new()
            .width(width)
            .height(height)
            .child(Stack::new(layers));
        let plan = ScrollArea::new(plan).horizontal();
        let plan = SizedBox::new().height(height).child(plan);
        let all = Row::new([
            self.names_of(theme, &rows),
            Widget::from(Expanded::new(plan)),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start);
        // A calendar runs from left to right in every language here.
        let all = Directionality::new(TextDirection::Ltr, all);
        let radius = theme.radius;
        let all = Container::new()
            .foreground_decoration(
                BoxDecoration::new()
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(radius)),
            )
            .child(ClipRRect::new(radius, all));
        Semantics::new(all)
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }
}

/// What one mounted plan keeps between builds.
#[derive(Clone, Default)]
struct Local {
    /// How far a drag went since the last whole day.
    rest: Rc<Cell<f32>>,
    /// One for each item.
    focus: Rc<RefCell<Vec<FocusNode>>>,
}

impl Local {
    fn focus(&self, place: usize) -> FocusNode {
        let mut focus = self.focus.borrow_mut();
        if focus.len() <= place {
            focus.resize_with(place + 1, FocusNode::new);
        }
        focus[place].clone()
    }
}

enum Line<'a> {
    Group(&'a str),
    /// With its place in the list of the owner.
    Item(usize, &'a GanttItem),
}

/// The items under the names of their groups, in the order of the groups.
fn lines(items: &[GanttItem]) -> Vec<Line<'_>> {
    let mut groups: Vec<&str> = Vec::new();
    for item in items {
        if !groups.contains(&item.group.as_str()) {
            groups.push(&item.group);
        }
    }
    let lines = groups.into_iter().flat_map(|group| {
        let own = items.iter().enumerate();
        let own = own.filter(move |(_, item)| item.group == group);
        let own = own.map(|(place, item)| Line::Item(place, item));
        std::iter::once(Line::Group(group)).chain(own)
    });
    lines.collect()
}

/// A count of days; plans are shorter than 65,535 days.
fn float(count: i32) -> f32 {
    let size = f32::from(u16::try_from(count.unsigned_abs()).unwrap_or(u16::MAX));
    if count < 0 { -size } else { size }
}

/// The whole days in `days`, which one movement of the pointer keeps small.
fn whole(days: f32) -> i32 {
    let count = (0_i32..400).take_while(|count| float(count + 1) <= days.abs());
    let count = i32::try_from(count.count()).unwrap_or(0);
    if days < 0.0 { -count } else { count }
}

#[derive(PartialEq)]
struct Grid {
    first: Date,
    days: i32,
    range: GanttRange,
    line: Color,
    weekend: Color,
}

fn draw(grid: &Grid, canvas: &mut Canvas, size: Size) {
    let day = grid.range.day();
    let line = stroke(grid.line, 1.0);
    for index in 0..grid.days {
        let date = grid.first.add_days(index);
        let x = float(index) * day;
        let free = matches!(date.weekday(), Weekday::Saturday | Weekday::Sunday);
        if free && grid.range == GanttRange::Days {
            let area = Rect::from_origin_size(
                Offset::new(x, HEADER),
                Size::new(day, size.height - HEADER),
            );
            canvas.draw_rect(area, &Paint::new().color(grid.weekend));
        }
        let starts = match grid.range {
            GanttRange::Days => true,
            GanttRange::Months | GanttRange::Quarters => date.day() == 1,
        };
        if starts && index > 0 {
            canvas.draw_line(Offset::new(x, 28.0), Offset::new(x, size.height), &line);
        }
    }
    let across = |y: f32| [Offset::new(0.0, y), Offset::new(size.width, y)];
    let [from, to] = across(HEADER);
    canvas.draw_line(from, to, &line);
}

impl From<Gantt> for Widget {
    fn from(value: Gantt) -> Self {
        Self::with_mounted_value(Local::default, move |local, context| {
            value.build(local, &Theme::of(context))
        })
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
