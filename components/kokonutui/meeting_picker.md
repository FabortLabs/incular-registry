# Meeting picker

Times at which two people are free, with why.

```sh
cargo incular add kokonutui/meeting_picker
```

- Works with incular 0.1.6
- Also adds: button, drawing, icon, kokonutui/face, motion, pressable, roving, roving_group, spinner, theme

## Usage

```rust
use crate::ui::{
    countdown::pause, kokonutui::meeting_picker::{Booking, MeetingPicker, MeetingTime},
};
use incular::prelude::*;
use std::time::Duration;

fn times() -> [MeetingTime; 3] {
    [
        MeetingTime::new("Tue", "Nov", 11, (600, 630))
            .busy(
                [(510, 570), (780, 870)],
                [(540, 600), (660, 720), (900, 960)],
            )
            .note("Before their 11:00"),
        MeetingTime::new("Wed", "Nov", 12, (870, 900))
            .busy([(540, 660), (930, 1020)], [(600, 750), (780, 870)]),
        MeetingTime::new("Thu", "Nov", 13, (960, 990))
            .busy([(600, 720), (840, 960)], [(510, 570), (720, 930)])
            .note("End of day for both"),
    ]
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Booking::Open(None)),
        |booking, _| {
            let picker = MeetingPicker::new(
                "Roadmap sync",
                "Priya Shah",
                times(),
                booking.clone(),
                |_| {},
            )
            .about("30 min · CET");
            let mut layers: Vec<Widget> = vec![picker.into()];
            if booking.get() == Booking::Running {
                // The calendar of a real app, as time that goes by.
                let booking = booking.clone();
                let time = Duration::from_millis(900);
                let work = pause(time, SizedBox::shrink(), move || {
                    booking.set(Booking::Booked);
                });
                layers.push(Positioned::new(work).left(0.0).top(0.0).into());
            }
            SizedBox::new()
                .width(420.0)
                .child(Stack::new(layers))
                .into()
        },
    )
}
```

## ui/kokonutui/meeting_picker.rs

```rust
//! Times at which two people are free, with why.

use super::{
    super::{
        button::Button,
        drawing::{center, drawing, filling},
        icon::{Glyph, icon},
        motion::glide,
        pressable::Pressable,
        roving::Direction,
        roving_group::{Choice, RovingGroup},
        spinner::Spinner,
        theme::{Theme, hex, mix},
    },
    face::{Face, face},
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, ExcludeSemantics, KeyedSubtree, ValueKey},
};
use std::{rc::Rc, time::Duration};

/// From and to, in minutes after midnight.
pub type Span = (u16, u16);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MeetingTime {
    weekday: String,
    month: String,
    day: u8,
    time: Span,
    yours: Vec<Span>,
    theirs: Vec<Span>,
    note: Option<String>,
}

impl MeetingTime {
    /// `weekday` and `month` are short, such as "Tue" and "Nov".
    #[must_use]
    pub fn new(weekday: impl Into<String>, month: impl Into<String>, day: u8, time: Span) -> Self {
        Self {
            weekday: weekday.into(),
            month: month.into(),
            day,
            time,
            yours: Vec::new(),
            theirs: Vec::new(),
            note: None,
        }
    }

    /// When you and they have something else on that day.
    #[must_use]
    pub fn busy(
        mut self,
        yours: impl IntoIterator<Item = Span>,
        theirs: impl IntoIterator<Item = Span>,
    ) -> Self {
        self.yours = yours.into_iter().collect();
        self.theirs = theirs.into_iter().collect();
        self
    }

    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Such as "Tue · 10:00 – 10:30".
    #[must_use]
    pub fn written(&self) -> String {
        let (from, to) = self.time;
        format!("{} · {} – {}", self.weekday, clock(from), clock(to))
    }
}

fn clock(minutes: u16) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

/// How far the invitation is.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Booking {
    /// Nothing is booked yet; with why the last try failed.
    Open(Option<String>),
    Running,
    Booked,
}

/// The booking is a signal you own: send the invitation in `on_book` and set
/// the booking as it goes on.
#[derive(Clone)]
pub struct MeetingPicker {
    title: String,
    with: String,
    times: Rc<[MeetingTime]>,
    booking: Signal<Booking>,
    about: String,
    on_book: Rc<dyn Fn(usize)>,
}

const BLUE: Color = hex(0x003b_82f6);

impl MeetingPicker {
    /// `with` is the name of the other one. `on_book` is given the place of
    /// the time in `times`.
    #[must_use]
    pub fn new(
        title: impl Into<String>,
        with: impl Into<String>,
        times: impl IntoIterator<Item = MeetingTime>,
        booking: Signal<Booking>,
        on_book: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            with: with.into(),
            times: times.into_iter().collect(),
            booking,
            about: String::new(),
            on_book: Rc::new(on_book),
        }
    }

    /// Shown at the top, such as "30 min · CET".
    #[must_use]
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = about.into();
        self
    }

    fn first_name(&self) -> &str {
        self.with.split_whitespace().next().unwrap_or(&self.with)
    }

    /// The times to pick from.
    fn list(&self, picked: &Signal<usize>, enabled: bool) -> Widget {
        let choices = self.times.iter().enumerate().map(|(index, time)| {
            let picked = picked.clone();
            let booking = self.booking.clone();
            let time = Rc::new(time.clone());
            let them = self.first_name().to_owned();
            let control = move |on: bool| {
                let (time, them) = (time.clone(), them.clone());
                Pressable::new(time.written(), move |theme, state| {
                    let fill = match (on, state.hovered) {
                        (true, _) => theme.accent,
                        (false, true) => mix(theme.card, theme.accent, 50),
                        (false, false) => theme.card,
                    };
                    let note = time.note.as_deref().unwrap_or("Open for both");
                    let head = head(&time, on, &time.written(), note, dot(on, theme), theme);
                    let mut parts = vec![head];
                    if on {
                        let lanes = lanes(&time, &them, theme);
                        parts.push(
                            Padding::new(EdgeInsets::only(52.0, 10.0, 0.0, 2.0), lanes).into(),
                        );
                    }
                    let parts = Column::new(parts)
                        .main_axis_size(MainAxisSize::Min)
                        .cross_axis_alignment(CrossAxisAlignment::Stretch);
                    let parts = AnimatedSize::new(Duration::from_millis(250), parts)
                        .alignment(Alignment::TOP_CENTER);
                    Container::new()
                        .padding(EdgeInsets::all(10.0))
                        .decoration(
                            BoxDecoration::new()
                                .color(fill)
                                .border_radius(BorderRadius::circular(14.0)),
                        )
                        .child(parts)
                        .into()
                })
                .radius(14.0)
                .semantics(move |own| own.role(SemanticRole::Radio).checked(on))
            };
            Choice {
                enabled,
                control: Rc::new(control),
                on_select: Rc::new(move || {
                    picked.set(index);
                    booking.set(Booking::Open(None));
                }),
            }
        });
        let picked = Some(picked.get());
        let list = RovingGroup::new(Direction::Vertical, choices, picked, |times| {
            Column::new(times)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        });
        Semantics::new(Widget::from(list))
            .role(SemanticRole::RadioGroup)
            .label("Pick a time")
            .explicit_child_nodes(true)
            .into()
    }

    /// The time that was taken, on its own.
    fn booked(&self, time: &MeetingTime, theme: &Theme) -> Widget {
        let sign = Container::new()
            .padding(EdgeInsets::symmetric(10.0, 4.0))
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.card, BLUE, 15))
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(Text::new("Booked").style(
                Theme::small(mix(theme.foreground, BLUE, 70)).font_weight(FontWeight::MEDIUM),
            ));
        let head = head(time, true, &self.title, &time.written(), sign.into(), theme);
        Padding::new(EdgeInsets::all(10.0), head).into()
    }

    fn foot(&self, booking: &Booking, picked: &Signal<usize>, theme: &Theme) -> Widget {
        let quiet = Theme::small(theme.muted_foreground);
        let row = match booking {
            Booking::Booked => {
                let sent = Text::new(format!("Invite sent to {}", self.first_name())).style(quiet);
                let sent = Semantics::new(sent)
                    .role(SemanticRole::Status)
                    .live_region(true);
                let faces = Row::new([
                    face(Face::new("You"), 24.0),
                    face(Face::new(&self.with), 24.0),
                ])
                .main_axis_size(MainAxisSize::Min)
                .spacing(2.0);
                Row::new([
                    ExcludeSemantics::new(faces).into(),
                    Flexible::new(sent).into(),
                    icon(Glyph::Check, 14.0, hex(0x0010_b981)),
                ])
            }
            Booking::Open(why) => {
                let left: Widget = why.as_ref().map_or_else(
                    || {
                        let busy = mix(theme.card, theme.foreground, 25);
                        Wrap::new([key(busy, "Busy", theme), key(BLUE, "Free for both", theme)])
                            .spacing(12.0)
                            .into()
                    },
                    |why| {
                        let why =
                            Text::new(why.clone()).style(Theme::small(theme.destructive_text()));
                        Semantics::new(why)
                            .role(SemanticRole::Alert)
                            .live_region(true)
                            .into()
                    },
                );
                Row::new([
                    Widget::from(Expanded::new(left)),
                    self.button(picked, false),
                ])
            }
            Booking::Running => Row::new([
                Widget::from(Expanded::new(Text::new("Sending the invite").style(quiet))),
                self.button(picked, true),
            ]),
        };
        Container::new()
            .height(48.0)
            .padding(EdgeInsets::only(12.0, 0.0, 6.0, 0.0))
            .child(row.spacing(10.0))
            .into()
    }

    fn button(&self, picked: &Signal<usize>, busy: bool) -> Widget {
        let place = picked.get();
        let Some(time) = self.times.get(place) else {
            return SizedBox::shrink().into();
        };
        let own = self.clone();
        let button = Button::new(format!("Book {}", time.weekday))
            .enabled(!busy)
            .on_press(move || {
                own.booking.set(Booking::Running);
                (own.on_book)(place);
            });
        if busy {
            button
                .leading(|color| Spinner::new("Booking").size(14.0).color(color).into())
                .into()
        } else {
            button.into()
        }
    }

    fn build(&self, picked: &Signal<usize>, theme: &Theme) -> Widget {
        let booking = self.booking.get();
        let quiet = Theme::small(theme.muted_foreground);
        let with = Text::new(format!("With {}", self.with))
            .style(
                quiet
                    .clone()
                    .color(theme.foreground)
                    .font_weight(FontWeight::MEDIUM),
            )
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let top = Row::new([
            Widget::from(Expanded::new(with)),
            Text::new(self.about.clone()).style(quiet).into(),
        ]);
        let top = Padding::new(EdgeInsets::symmetric(12.0, 8.0), top);
        let time = self.times.get(picked.get());
        let booked = time.filter(|_| booking == Booking::Booked);
        let (key, times) = booked.map_or_else(
            || (0, self.list(picked, matches!(booking, Booking::Open(_)))),
            |time| (1, self.booked(time, theme)),
        );
        let times = KeyedSubtree::new(ValueKey::new(key), times);
        let times =
            AnimatedSize::new(Duration::from_millis(300), times).alignment(Alignment::TOP_CENTER);
        let sheet = Container::new()
            .padding(EdgeInsets::all(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(18.0)),
            )
            .child(times);
        let all = Column::new([
            Widget::from(top),
            sheet.into(),
            self.foot(&booking, picked, theme),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
        Container::new()
            .padding(EdgeInsets::all(4.0))
            .decoration(
                BoxDecoration::new()
                    .color(mix(theme.background, theme.foreground, 5))
                    .border_radius(BorderRadius::circular(22.0)),
            )
            .child(all)
            .into()
    }
}

/// The leaf of the calendar, two lines, and `sign` at the end.
fn head(
    time: &MeetingTime,
    on: bool,
    title: &str,
    note: &str,
    sign: Widget,
    theme: &Theme,
) -> Widget {
    let (band, ink) = if on {
        (hex(0x00dc_2626), hex(0x00ff_ffff))
    } else {
        (theme.muted, theme.muted_foreground)
    };
    let month = Text::new(time.month.to_uppercase()).style(
        Theme::small(ink)
            .font_size(9.0)
            .font_weight(FontWeight::W600),
    );
    let month = Container::new()
        .color(band)
        .padding(EdgeInsets::symmetric(0.0, 1.0))
        .child(Center::new(month).height_factor(1.0));
    let day = Text::new(time.day.to_string())
        .style(Theme::label(theme.foreground).font_weight(FontWeight::W600));
    let day = Padding::new(
        EdgeInsets::symmetric(0.0, 3.0),
        Center::new(day).height_factor(1.0),
    );
    let leaf = Column::new([Widget::from(month), day.into()])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
    let leaf = Container::new()
        .width(40.0)
        .decoration(
            BoxDecoration::new()
                .color(theme.background)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(9.0)),
        )
        .child(ClipRRect::new(BorderRadius::circular(8.0), leaf));
    let line = |text: &str, style| {
        Text::new(text)
            .style(style)
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis)
    };
    let texts = Column::new([
        line(title, Theme::label(theme.foreground)),
        line(note, Theme::small(theme.muted_foreground)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Start);
    Row::new([Widget::from(leaf), Expanded::new(texts).into(), sign])
        .spacing(12.0)
        .into()
}

fn dot(on: bool, theme: &Theme) -> Widget {
    let share = if on { 1.0 } else { 0.0 };
    let (empty, page) = (theme.input, theme.background);
    glide(
        share,
        share,
        Duration::from_millis(150),
        move |share: f32| {
            drawing(
                Size::new(16.0, 16.0),
                (share, empty, page),
                |(share, empty, page), canvas, size| {
                    let middle = center(size);
                    let ring = if *share > 0.5 { BLUE } else { *empty };
                    canvas.draw_circle(middle, 8.0, &Paint::new().color(ring));
                    let hole = 4.2f32.mul_add(-share, 7.0);
                    canvas.draw_circle(middle, hole, &Paint::new().color(*page));
                },
            )
        },
    )
}

/// From 8:00 to 18:00, as a share of the width.
fn across(minutes: u16) -> f32 {
    let into_day = f32::from(minutes) - 480.0;
    (into_day / 600.0).clamp(0.0, 1.0)
}

/// Both days one above the other, with the time across them.
fn lanes(time: &MeetingTime, them: &str, theme: &Theme) -> Widget {
    let quiet = Theme::small(theme.muted_foreground).font_size(11.0);
    let name = |text: &str| {
        let text = Text::new(text)
            .style(quiet.clone())
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        SizedBox::new()
            .height(16.0)
            .child(Align::new(Alignment::CENTER_LEFT, text))
    };
    let names = Column::new([name("You"), name(them), name("")])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start);
    let value = (
        [time.yours.clone(), time.theirs.clone()],
        time.time,
        mix(theme.card, theme.foreground, 10),
        mix(theme.card, theme.foreground, 30),
    );
    let bars = filling(value, |(days, time, track, busy), canvas, size| {
        let bar = |canvas: &mut Canvas, span: (f32, f32), top: f32, height: f32, color| {
            let place = Offset::new(span.0 * size.width, top);
            let width = ((span.1 - span.0) * size.width).max(4.0);
            let area = Rect::from_origin_size(place, Size::new(width, height));
            let radius = (height / 2.0).min(3.0);
            canvas.draw_rrect(RRect::uniform(area, radius), &Paint::new().color(color));
        };
        for (day, top) in days.iter().zip([5.0, 21.0]) {
            bar(canvas, (0.0, 1.0), top, 6.0, *track);
            for (from, to) in day {
                bar(canvas, (across(*from), across(*to)), top, 6.0, *busy);
            }
        }
        let picked = (across(time.0), across(time.1));
        bar(canvas, picked, 1.0, 30.0, BLUE);
    });
    let bars = SizedBox::new().height(32.0).child(bars);
    let hours = [540_u16, 720, 900].map(|hour| {
        let text = Text::new(clock(hour)).style(quiet.clone().font_size(10.0));
        Align::new(Alignment::new(across(hour).mul_add(2.0, -1.0), 0.0), text)
    });
    let hours = SizedBox::new().height(16.0).child(Stack::new(hours));
    let bars = Column::new([bars, hours])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
    let all = Row::new([
        SizedBox::new().width(48.0).child(names).into(),
        Widget::from(Expanded::new(bars)),
    ])
    .cross_axis_alignment(CrossAxisAlignment::Start);
    ExcludeSemantics::new(all).into()
}

fn key(color: Color, name: &str, theme: &Theme) -> Widget {
    let line = Container::new().width(10.0).height(4.0).decoration(
        BoxDecoration::new()
            .color(color)
            .border_radius(BorderRadius::circular(2.0)),
    );
    let name = Text::new(name).style(Theme::small(theme.muted_foreground));
    Row::new([Widget::from(line), name.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(6.0)
        .into()
}

impl From<MeetingPicker> for Widget {
    fn from(value: MeetingPicker) -> Self {
        Self::with_mounted_value(
            || Signal::new(0),
            move |picked, context| value.build(picked, &Theme::of(context)),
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
