//! Where somebody worked and as what, each position with more to read.

use super::super::{
    drawing::{drawing, stroke},
    motion::glide,
    pressable::Pressable,
    theme::{Theme, hex},
};
use incular::{
    prelude::*,
    widgets::{AnimatedSize, ExcludeSemantics},
};
use std::{collections::BTreeSet, fmt, rc::Rc, time::Duration};

/// A month of a year.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct YearMonth {
    year: u16,
    month: u16,
}

impl YearMonth {
    /// `month` is from 1 to 12, and is made to be.
    #[must_use]
    pub fn new(year: u16, month: u16) -> Self {
        Self {
            year,
            month: month.clamp(1, 12),
        }
    }

    const fn count(self) -> u32 {
        self.year as u32 * 12 + self.month as u32
    }
}

impl fmt::Display for YearMonth {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{:02}.{}", self.month, self.year)
    }
}

/// How long it is from one month to another, both included, such as `2y 3m`.
/// It is empty if the last is before the first.
#[must_use]
pub fn months(from: YearMonth, to: YearMonth) -> String {
    let Some(months) = (to.count() + 1).checked_sub(from.count()) else {
        return String::new();
    };
    match (months / 12, months % 12) {
        (0, 0) => String::new(),
        (0, months) => format!("{months}m"),
        (years, 0) => format!("{years}y"),
        (years, months) => format!("{years}y {months}m"),
    }
}

/// What somebody was at an employer.
#[derive(Clone, Debug)]
pub struct Position {
    title: String,
    kind: String,
    from: YearMonth,
    to: Option<YearMonth>,
    about: String,
    skills: Vec<String>,
    open: bool,
}

impl Position {
    #[must_use]
    pub fn new(title: impl Into<String>, from: YearMonth) -> Self {
        Self {
            title: title.into(),
            kind: String::new(),
            from,
            to: None,
            about: String::new(),
            skills: Vec::new(),
            open: false,
        }
    }

    /// The last month. Without it the position is held today.
    #[must_use]
    pub const fn to(mut self, to: YearMonth) -> Self {
        self.to = Some(to);
        self
    }

    /// Such as "Full-time".
    #[must_use]
    pub fn kind(mut self, kind: impl Into<String>) -> Self {
        self.kind = kind.into();
        self
    }

    /// What is read when it is opened.
    #[must_use]
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = about.into();
        self
    }

    #[must_use]
    pub fn skills(mut self, skills: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.skills = skills.into_iter().map(Into::into).collect();
        self
    }

    /// Starts opened.
    #[must_use]
    pub const fn open(mut self) -> Self {
        self.open = true;
        self
    }

    /// The kind, the time and how long that is.
    fn facts(&self, today: YearMonth) -> String {
        let end = self.to.map_or_else(|| "now".into(), |to| to.to_string());
        let mut facts = vec![format!("{} – {end}", self.from)];
        if !self.kind.is_empty() {
            facts.insert(0, self.kind.clone());
        }
        let long = months(self.from, self.to.unwrap_or(today));
        if !long.is_empty() {
            facts.push(long);
        }
        facts.join("  ·  ")
    }
}

#[derive(Clone, Debug)]
pub struct Employer {
    name: String,
    positions: Vec<Position>,
}

impl Employer {
    #[must_use]
    pub fn new(name: impl Into<String>, positions: impl IntoIterator<Item = Position>) -> Self {
        Self {
            name: name.into(),
            positions: positions.into_iter().collect(),
        }
    }
}

/// As wide as its parent.
#[derive(Clone, Debug)]
pub struct WorkExperience {
    employers: Rc<[Employer]>,
    today: YearMonth,
}

type Open = Signal<BTreeSet<(usize, usize)>>;

impl WorkExperience {
    /// `today` is for how long the positions of today are held.
    #[must_use]
    pub fn new(employers: impl IntoIterator<Item = Employer>, today: YearMonth) -> Self {
        Self {
            employers: employers.into_iter().collect(),
            today,
        }
    }

    fn position(&self, place: (usize, usize), open: &Open, theme: &Theme) -> Widget {
        let position = &self.employers[place.0].positions[place.1];
        let is_open = open.get().contains(&place);
        let (title, facts) = (position.title.clone(), position.facts(self.today));
        let more = !position.about.is_empty();
        let said = facts.clone();
        let own = open.clone();
        let head = Pressable::new(title.clone(), move |theme, state| {
            let fill = if state.hovered {
                theme.muted
            } else {
                Color::TRANSPARENT
            };
            let title = Text::new(title.clone()).style(Theme::label(theme.foreground));
            let facts = Text::new(facts.clone()).style(Theme::small(theme.muted_foreground));
            let words = Column::new([title, facts])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(4.0);
            let mut row = vec![Widget::from(Expanded::new(words))];
            if more {
                row.push(chevrons(is_open, 16.0, theme.muted_foreground));
            }
            let row = Container::new()
                .padding(EdgeInsets::symmetric(8.0, 6.0))
                .decoration(
                    BoxDecoration::new()
                        .color(fill)
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Row::new(row).cross_axis_alignment(CrossAxisAlignment::Start));
            ExcludeSemantics::new(row).into()
        })
        .enabled(more)
        .semantics(move |semantics| {
            let semantics = semantics.description(said.clone());
            if more {
                semantics.expanded(is_open)
            } else {
                semantics
            }
        })
        .on_press(move || {
            own.update(|open| {
                if !open.remove(&place) {
                    open.insert(place);
                }
            });
        });
        let mut parts = vec![Widget::from(head)];
        if more {
            let about: Widget = if is_open {
                let style = Theme::text(theme.muted_foreground).line_height_absolute(22.0);
                let about = Text::new(position.about.clone()).style(style);
                Padding::new(EdgeInsets::symmetric(8.0, 6.0), about).into()
            } else {
                SizedBox::new().width(f32::INFINITY).into()
            };
            parts.push(AnimatedSize::new(Duration::from_millis(200), about).into());
        }
        if !position.skills.is_empty() {
            let skills = position.skills.iter().map(|skill| {
                let skill = Text::new(skill.clone())
                    .style(Theme::mono(Theme::small(theme.muted_foreground)));
                Container::new()
                    .padding(EdgeInsets::symmetric(6.0, 2.0))
                    .decoration(
                        BoxDecoration::new()
                            .color(theme.muted)
                            .border(Border::new(1.0, theme.border))
                            .border_radius(BorderRadius::circular(6.0)),
                    )
                    .child(skill)
            });
            let skills = Wrap::new(skills).spacing(6.0).run_spacing(6.0);
            parts.push(Padding::new(EdgeInsets::only(8.0, 6.0, 8.0, 0.0), skills).into());
        }
        Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn employer(&self, index: usize, open: &Open, theme: &Theme) -> Widget {
        const LINE: f32 = 24.0;
        let employer = &self.employers[index];
        let current = employer.positions.iter().any(|one| one.to.is_none());
        let color = if current {
            hex(0x0e_a5_e9)
        } else {
            theme.input
        };
        let dot = Container::new().width(8.0).height(8.0).decoration(
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(4.0)),
        );
        let dot = SizedBox::new()
            .width(LINE)
            .child(Center::new(dot).height_factor(1.0));
        let dot = if current {
            Semantics::new(dot).label("Current employer").into()
        } else {
            Widget::from(dot)
        };
        let name = Text::new(employer.name.clone()).style(Theme::title(theme.foreground));
        let head = Row::new([dot, Expanded::new(name).into()]).spacing(8.0);
        let positions = 0..employer.positions.len();
        let positions = positions.map(|place| self.position((index, place), open, theme));
        let positions = Column::new(positions)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(10.0);
        // A line leads from the dot along the positions.
        let positions = Padding::new(EdgeInsets::only(LINE, 8.0, 0.0, 0.0), positions);
        let line = Container::new().width(1.0).color(theme.border);
        let line = Positioned::new(line).left(LINE / 2.0).top(8.0).bottom(0.0);
        let positions = Stack::new([Widget::from(positions), line.into()]);
        Column::new([Widget::from(head), positions.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn opened(&self) -> BTreeSet<(usize, usize)> {
        let employers = self.employers.iter().enumerate();
        let opened = employers.flat_map(|(employer, one)| {
            let positions = one.positions.iter().enumerate();
            let opened = positions.filter(|(_, position)| position.open);
            opened.map(move |(position, _)| (employer, position))
        });
        opened.collect()
    }
}

/// Two chevrons that point away from each other, or to each other when open.
#[must_use]
pub fn chevrons(open: bool, size: f32, color: Color) -> Widget {
    let goal = if open { 1.0 } else { 0.0 };
    glide(goal, goal, Duration::from_millis(150), move |turn: f32| {
        drawing(
            Size::new(size, size),
            (turn, color),
            |&(turn, color), canvas, size| {
                let unit = size.width / 24.0;
                let paint = stroke(color, 2.0 * unit);
                let mut chevron = |outer: f32, inner: f32| {
                    let (side, tip) = (
                        (outer - inner).mul_add(turn, inner),
                        (inner - outer).mul_add(turn, outer),
                    );
                    let at = |x: f32, y: f32| Offset::new(x * unit, y * unit);
                    canvas.draw_line(at(7.0, side), at(12.0, tip), &paint);
                    canvas.draw_line(at(12.0, tip), at(17.0, side), &paint);
                };
                chevron(4.0, 9.0);
                chevron(20.0, 15.0);
            },
        )
    })
}

impl From<WorkExperience> for Widget {
    fn from(value: WorkExperience) -> Self {
        let opened = value.opened();
        Self::with_mounted_value(
            move || Signal::new(opened.clone()),
            move |open, context| {
                let theme = Theme::of(context);
                let employers = 0..value.employers.len();
                let employers = employers.map(|index| value.employer(index, open, &theme));
                Column::new(employers)
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(24.0)
                    .into()
            },
        )
    }
}

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
