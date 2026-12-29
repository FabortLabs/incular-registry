# Query builder

Conditions in groups, joined by "and" or "or", such as for a search.

```sh
cargo incular add diceui/query_builder
```

- Works with incular 0.1.6
- Also adds: button, icon, input, select, theme

## Usage

```rust
use crate::ui::{
    diceui::query_builder::{Compare, Query, QueryBuilder},
    theme::Theme,
};
use incular::prelude::*;

const FIELDS: [&str; 4] = ["Name", "City", "Age", "Orders"];

fn sized(child: impl Into<Widget>) -> Widget {
    SizedBox::new().width(520.0).child(child).into()
}

pub fn preview() -> Widget {
    let start = Query::all([
        Query::rule(1, Compare::Is, "Paris"),
        Query::any([
            Query::rule(2, Compare::Above, "30"),
            Query::rule(3, Compare::Below, "5"),
        ]),
    ]);
    let query = Signal::new(start.clone());
    let changed = query.clone();
    let builder = QueryBuilder::new(FIELDS, start).on_change(move |now| {
        changed.set(now.clone());
    });
    let words = Builder::new(move |context| {
        let fields = FIELDS.map(str::to_owned);
        let words = query.get().words(&fields).to_string();
        let style = Theme::small(Theme::of(context).muted_foreground);
        Text::new(words).style(style).into()
    });
    sized(
        Column::new([Widget::from(builder), words.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0),
    )
}
```

## Examples

### Without groups

```rust
use crate::ui::diceui::query_builder::{Compare, Query, QueryBuilder};
use incular::prelude::*;

const FIELDS: [&str; 4] = ["Name", "City", "Age", "Orders"];

fn sized(child: impl Into<Widget>) -> Widget {
    SizedBox::new().width(520.0).child(child).into()
}

pub fn flat() -> Widget {
    let start = Query::any([Query::rule(0, Compare::Contains, "son")]);
    sized(QueryBuilder::new(FIELDS, start).depth(1))
}
```

## ui/diceui/query_builder.rs

```rust
//! Conditions in groups, joined by "and" or "or", such as for a search.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    select::{Select, SelectOption},
    theme::Theme,
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::{cell::Cell, fmt, rc::Rc};

type OnChange = Rc<dyn Fn(&Query)>;

/// How the parts of a group are joined.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Join {
    /// Every part must hold.
    #[default]
    And,
    /// One part is enough.
    Or,
}

/// How a condition compares.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Compare {
    #[default]
    Is,
    IsNot,
    Contains,
    Above,
    Below,
    IsEmpty,
}

impl Compare {
    const ALL: [Self; 6] = [
        Self::Is,
        Self::IsNot,
        Self::Contains,
        Self::Above,
        Self::Below,
        Self::IsEmpty,
    ];

    const fn name(self) -> &'static str {
        match self {
            Self::Is => "is",
            Self::IsNot => "is not",
            Self::Contains => "contains",
            Self::Above => "above",
            Self::Below => "below",
            Self::IsEmpty => "empty",
        }
    }
}

/// A condition or a group of them.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Query {
    Rule {
        /// The number of the field, counted from 0.
        field: usize,
        compare: Compare,
        value: String,
    },
    Group {
        join: Join,
        parts: Vec<Self>,
    },
}

impl Query {
    /// A group whose parts must all hold.
    #[must_use]
    pub fn all(parts: impl IntoIterator<Item = Self>) -> Self {
        Self::Group {
            join: Join::And,
            parts: parts.into_iter().collect(),
        }
    }

    /// A group of which one part must hold.
    #[must_use]
    pub fn any(parts: impl IntoIterator<Item = Self>) -> Self {
        Self::Group {
            join: Join::Or,
            parts: parts.into_iter().collect(),
        }
    }

    #[must_use]
    pub fn rule(field: usize, compare: Compare, value: impl Into<String>) -> Self {
        Self::Rule {
            field,
            compare,
            value: value.into(),
        }
    }

    /// The query in words, with these names for the fields.
    #[must_use]
    pub fn words<'a>(&'a self, fields: &'a [String]) -> impl fmt::Display + 'a {
        Words {
            query: self,
            fields,
        }
    }
}

struct Words<'a> {
    query: &'a Query,
    fields: &'a [String],
}

impl fmt::Display for Words<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (join, parts) = match self.query {
            Query::Rule {
                field,
                compare,
                value,
            } => {
                let field = self.fields.get(*field).map_or("?", String::as_str);
                write!(formatter, "{field} {}", compare.name())?;
                if *compare != Compare::IsEmpty {
                    write!(formatter, " \"{value}\"")?;
                }
                return Ok(());
            }
            Query::Group { join, parts } => (join, parts),
        };
        for (index, query) in parts.iter().enumerate() {
            if index > 0 {
                formatter.write_str(match join {
                    Join::And => " and ",
                    Join::Or => " or ",
                })?;
            }
            let part = Words {
                query,
                fields: self.fields,
            };
            match query {
                Query::Rule { .. } => write!(formatter, "{part}")?,
                Query::Group { .. } => write!(formatter, "({part})")?,
            }
        }
        Ok(())
    }
}

/// A part while it is edited: what its controls are bound to.
#[derive(Clone)]
struct Part {
    id: u32,
    kind: Kind,
}

impl PartialEq for Part {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

#[derive(Clone)]
enum Kind {
    Rule {
        field: Signal<Option<usize>>,
        compare: Signal<Option<Compare>>,
        value: TextEditingController,
    },
    Group(Group),
}

#[derive(Clone)]
struct Group {
    join: Signal<Option<Join>>,
    parts: Signal<Vec<Part>>,
}

impl Part {
    fn new(next: &Cell<u32>, query: &Query) -> Self {
        let id = next.get();
        next.set(id + 1);
        let kind = match query {
            Query::Rule {
                field,
                compare,
                value,
            } => Kind::Rule {
                field: Signal::new(Some(*field)),
                compare: Signal::new(Some(*compare)),
                value: TextEditingController::with_text(value.clone()),
            },
            Query::Group { join, parts } => Kind::Group(Group::new(next, *join, parts)),
        };
        Self { id, kind }
    }

    fn query(&self) -> Query {
        match &self.kind {
            Kind::Rule {
                field,
                compare,
                value,
            } => Query::Rule {
                field: field.get_untracked().unwrap_or_default(),
                compare: compare.get_untracked().unwrap_or_default(),
                value: value.text(),
            },
            Kind::Group(group) => group.query(),
        }
    }
}

impl Group {
    fn new(next: &Cell<u32>, join: Join, parts: &[Query]) -> Self {
        let parts = parts.iter().map(|part| Part::new(next, part)).collect();
        Self {
            join: Signal::new(Some(join)),
            parts: Signal::new(parts),
        }
    }

    fn query(&self) -> Query {
        let parts = self.parts.get_untracked();
        Query::Group {
            join: self.join.get_untracked().unwrap_or_default(),
            parts: parts.iter().map(Part::query).collect(),
        }
    }
}

struct Local {
    root: Group,
    next: Cell<u32>,
}

/// Starts with a query and tells you of every change.
#[derive(Clone)]
pub struct QueryBuilder {
    fields: Rc<[String]>,
    start: Query,
    depth: u8,
    on_change: Option<OnChange>,
}

impl QueryBuilder {
    /// `fields` are what can be compared.
    #[must_use]
    pub fn new<S: Into<String>>(fields: impl IntoIterator<Item = S>, start: Query) -> Self {
        Self {
            fields: fields.into_iter().map(Into::into).collect(),
            start,
            depth: 3,
            on_change: None,
        }
    }

    /// How many groups can be in each other.
    #[must_use]
    pub fn depth(mut self, depth: u8) -> Self {
        self.depth = depth.max(1);
        self
    }

    #[must_use]
    pub fn on_change(mut self, callback: impl Fn(&Query) + 'static) -> Self {
        self.on_change = Some(Rc::new(callback));
        self
    }

    fn changed(&self, root: &Group) {
        if let Some(on_change) = &self.on_change {
            on_change(&root.query());
        }
    }

    /// Each control tells of its change with one of these.
    fn teller<T>(&self, local: &Local) -> impl Fn(T) + 'static + use<T> {
        let (own, root) = (self.clone(), local.root.clone());
        move |_| own.changed(&root)
    }

    fn rule(
        &self,
        local: &Local,
        field: &Signal<Option<usize>>,
        compare: &Signal<Option<Compare>>,
        value: &TextEditingController,
    ) -> Widget {
        let fields = self.fields.iter().enumerate();
        let fields = fields.map(|(index, name)| SelectOption::new(index, name.clone()));
        let fields = Select::new("Field", field.clone(), fields).on_change(self.teller(local));
        let compares = Compare::ALL.map(|compare| SelectOption::new(compare, compare.name()));
        let compares =
            Select::new("Comparison", compare.clone(), compares).on_change(self.teller(local));
        let mut parts: Vec<Widget> = vec![
            Expanded::new(fields).flex(6).into(),
            Expanded::new(compares).flex(6).into(),
        ];
        if compare.get() != Some(Compare::IsEmpty) {
            let value = Input::new("Value", value.clone())
                .placeholder("Value")
                .on_change(self.teller(local));
            parts.push(Expanded::new(value).flex(5).into());
        }
        Expanded::new(Row::new(parts).spacing(6.0)).into()
    }

    fn part(
        &self,
        local: &Rc<Local>,
        group: &Group,
        part: &Part,
        depth: u8,
        theme: Theme,
    ) -> Widget {
        let content: Widget = match &part.kind {
            Kind::Rule {
                field,
                compare,
                value,
            } => {
                let (own, local) = (self.clone(), local.clone());
                let (field, compare, value) = (field.clone(), compare.clone(), value.clone());
                Builder::new(move |_| own.rule(&local, &field, &compare, &value)).into()
            }
            Kind::Group(inner) => {
                let inner = self.group(local, inner, depth + 1, theme);
                Expanded::new(inner).into()
            }
        };
        let what = match part.kind {
            Kind::Rule { .. } => "Remove condition",
            Kind::Group(_) => "Remove group",
        };
        let (own, root) = (self.clone(), local.root.clone());
        let (parts, id) = (group.parts.clone(), part.id);
        let remove = Button::icon(what, |color| icon(Glyph::Close, 14.0, color))
            .variant(ButtonVariant::Ghost)
            .on_press(move || {
                parts.update(|parts| parts.retain(|part| part.id != id));
                own.changed(&root);
            });
        let row = Row::new([content, remove.into()])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(4.0);
        KeyedSubtree::new(ValueKey::new(id), row).into()
    }

    fn group(&self, local: &Rc<Local>, group: &Group, depth: u8, theme: Theme) -> Widget {
        let (own, local, group) = (self.clone(), local.clone(), group.clone());
        Builder::new(move |_| {
            let joins = [
                SelectOption::new(Join::And, "And"),
                SelectOption::new(Join::Or, "Or"),
            ];
            let joins =
                Select::new("Joined by", group.join.clone(), joins).on_change(own.teller(&local));
            let joins = SizedBox::new().width(84.0).child(joins);
            let add = |label: &str, new: Query| {
                let (own, local, parts) = (own.clone(), local.clone(), group.parts.clone());
                Button::new(label)
                    .size(ButtonSize::Small)
                    .variant(ButtonVariant::Outline)
                    .leading(|color| icon(Glyph::Plus, 12.0, color))
                    .on_press(move || {
                        let part = Part::new(&local.next, &new);
                        parts.update(|parts| parts.push(part));
                        own.changed(&local.root);
                    })
            };
            let rule = Query::rule(0, Compare::Is, "");
            let nested =
                (depth < own.depth).then(|| add("Group", Query::all([rule.clone()])).into());
            let head = [joins.into(), add("Condition", rule).into()];
            let head = Wrap::new(head.into_iter().chain(nested).collect::<Vec<Widget>>())
                .spacing(6.0)
                .run_spacing(6.0);
            let parts = group.parts.get();
            let parts = parts
                .iter()
                .map(|part| own.part(&local, &group, part, depth, theme));
            let parts = std::iter::once(head.into()).chain(parts);
            let parts = Column::new(parts.collect::<Vec<Widget>>())
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(8.0);
            Container::new()
                .padding(EdgeInsets::all(10.0))
                .decoration(
                    BoxDecoration::new()
                        .color(if depth % 2 == 0 {
                            theme.background
                        } else {
                            theme.card
                        })
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(parts)
                .into()
        })
        .into()
    }
}

impl From<QueryBuilder> for Widget {
    fn from(value: QueryBuilder) -> Self {
        let start = value.start.clone();
        Self::with_mounted_value(
            move || {
                let next = Cell::new(0);
                let root = match &start {
                    Query::Group { join, parts } => Group::new(&next, *join, parts),
                    rule @ Query::Rule { .. } => {
                        Group::new(&next, Join::And, std::slice::from_ref(rule))
                    }
                };
                Rc::new(Local { root, next })
            },
            move |local, context| value.group(local, &local.root, 1, Theme::of(context)),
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
