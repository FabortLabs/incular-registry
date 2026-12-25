# Data table

A table that the user sorts, searches, pages through and selects from.

```sh
cargo incular add data_table
```

- Works with incular 0.1.6
- Also adds: checkbox, icon, input, pagination, pressable, table, theme

## Usage

```rust
use crate::ui::data_table::{DataColumn, DataTable};
use incular::prelude::*;
use std::collections::BTreeSet;

struct Invoice {
    customer: &'static str,
    status: &'static str,
    euros: u32,
}

pub fn preview() -> Widget {
    let invoice = |customer, status, euros| Invoice {
        customer,
        status,
        euros,
    };
    let invoices = [
        invoice("Ada", "Paid", 250),
        invoice("Grace", "Pending", 150),
        invoice("Katherine", "Paid", 350),
        invoice("Margaret", "Unpaid", 450),
        invoice("Radia", "Paid", 120),
    ];
    let columns = [
        DataColumn::new("Customer", |invoice: &Invoice| invoice.customer.to_owned())
            .sort_by(|first, second| first.customer.cmp(second.customer)),
        DataColumn::new("Status", |invoice: &Invoice| invoice.status.to_owned()),
        DataColumn::new("Amount", |invoice: &Invoice| format!("€{}", invoice.euros))
            .sort_by(|first, second| first.euros.cmp(&second.euros))
            .align_end(),
    ];
    let selected = Signal::new(BTreeSet::from([1]));
    DataTable::new("Invoices", columns, invoices)
        .page_size(4)
        .search("Search")
        .selected(selected)
        .into()
}
```

## Examples

### Rows of data

Without a search field or selection. Every row is on one page.

```rust
use crate::ui::data_table::{DataColumn, DataTable};
use incular::prelude::*;

pub fn plain() -> Widget {
    let columns = [
        DataColumn::new("City", |(city, _): &(&str, u32)| (*city).to_owned()),
        DataColumn::new("People", |(_, people): &(&str, u32)| people.to_string()).align_end(),
    ];
    let cities = [("Lisbon", 545_000), ("Porto", 232_000), ("Braga", 193_000)];
    DataTable::new("Cities", columns, cities).into()
}
```

### Sorting

A column with `sort_by` sorts when its title is pressed, and the other way when it is pressed again.

```rust
use crate::ui::data_table::{DataColumn, DataTable};
use incular::prelude::*;

pub fn sorting() -> Widget {
    let columns = [
        DataColumn::new("Task", |(task, _): &(&str, u8)| (*task).to_owned())
            .sort_by(|one, other| one.0.cmp(other.0)),
        DataColumn::new("Priority", |(_, priority): &(&str, u8)| {
            priority.to_string()
        })
        .sort_by(|one, other| one.1.cmp(&other.1))
        .align_end(),
    ];
    let tasks = [("Test it", 2), ("Write it", 1), ("Ship it", 3)];
    DataTable::new("Tasks", columns, tasks).into()
}
```

### Your own cells

```rust
use crate::ui::{
    badge::{Badge, BadgeVariant},
    data_table::{DataColumn, DataTable},
};
use incular::prelude::*;

pub fn cells() -> Widget {
    let columns = [
        DataColumn::new("Order", |(order, _): &(&str, bool)| (*order).to_owned()),
        DataColumn::new("Status", |(_, sent): &(&str, bool)| {
            if *sent { "Sent" } else { "Open" }.to_owned()
        })
        .cell(|(_, sent)| {
            if *sent {
                Badge::new("Sent").variant(BadgeVariant::Secondary).into()
            } else {
                Badge::new("Open").into()
            }
        }),
    ];
    DataTable::new("Orders", columns, [("A-104", true), ("A-105", false)]).into()
}
```

## ui/data_table.rs

```rust
//! A table that the user sorts, searches, pages through and selects from.

use super::{
    checkbox::Checkbox,
    icon::{Glyph, icon},
    input::Input,
    pagination::Pagination,
    pressable::Pressable,
    table::{Table, TableCell, TableColumn},
    theme::Theme,
};
use incular::prelude::*;
use std::{cmp::Ordering, collections::BTreeSet, rc::Rc};

type Compare<T> = Rc<dyn Fn(&T, &T) -> Ordering>;
type Say<T> = Rc<dyn Fn(&T) -> String>;
type Draw<T> = Rc<dyn Fn(&T) -> Widget>;

/// One column of a [`DataTable`].
#[derive(Clone)]
pub struct DataColumn<T> {
    title: String,
    text: Say<T>,
    cell: Option<Draw<T>>,
    compare: Option<Compare<T>>,
    flex: u32,
    end: bool,
}

impl<T> DataColumn<T> {
    /// `text` returns what a cell shows and what a search looks through.
    #[must_use]
    pub fn new(title: impl Into<String>, text: impl Fn(&T) -> String + 'static) -> Self {
        Self {
            title: title.into(),
            text: Rc::new(text),
            cell: None,
            compare: None,
            flex: 1,
            end: false,
        }
    }

    /// Shows a widget in place of the text.
    #[must_use]
    pub fn cell(mut self, cell: impl Fn(&T) -> Widget + 'static) -> Self {
        self.cell = Some(Rc::new(cell));
        self
    }

    /// Lets the user sort by this column.
    #[must_use]
    pub fn sort_by(mut self, compare: impl Fn(&T, &T) -> Ordering + 'static) -> Self {
        self.compare = Some(Rc::new(compare));
        self
    }

    /// The column's share of the width. Defaults to 1.
    #[must_use]
    pub const fn flex(mut self, flex: u32) -> Self {
        self.flex = flex;
        self
    }

    /// Lines the cells up at the end, for amounts.
    #[must_use]
    pub const fn align_end(mut self) -> Self {
        self.end = true;
        self
    }
}

/// The column that rows are sorted by.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

/// Rows of your data. Its parent must bound its width.
#[derive(Clone)]
pub struct DataTable<T: 'static> {
    label: String,
    columns: Rc<[DataColumn<T>]>,
    rows: Rc<[T]>,
    page_size: usize,
    search: Option<String>,
    selected: Option<Signal<BTreeSet<usize>>>,
}

/// The state one mounted table keeps between builds.
struct Local {
    query: TextEditingController,
    sort: Signal<Option<Sort>>,
    page: Signal<usize>,
}

impl<T: 'static> DataTable<T> {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        columns: impl IntoIterator<Item = DataColumn<T>>,
        rows: impl IntoIterator<Item = T>,
    ) -> Self {
        Self {
            label: label.into(),
            columns: columns.into_iter().collect(),
            rows: rows.into_iter().collect(),
            page_size: 10,
            search: None,
            selected: None,
        }
    }

    /// How many rows a page has. Defaults to 10.
    #[must_use]
    pub fn page_size(mut self, rows: usize) -> Self {
        self.page_size = rows.max(1);
        self
    }

    /// Shows a search field with this placeholder.
    #[must_use]
    pub fn search(mut self, placeholder: impl Into<String>) -> Self {
        self.search = Some(placeholder.into());
        self
    }

    /// Shows a checkbox on each row. `selected` holds the positions of the
    /// chosen rows in the data you gave, whatever order they are shown in.
    #[must_use]
    pub fn selected(mut self, selected: Signal<BTreeSet<usize>>) -> Self {
        self.selected = Some(selected);
        self
    }

    /// The positions of the rows to show: those with every word of `query`,
    /// in order.
    #[must_use]
    pub fn shown(&self, query: &str, sort: Option<Sort>) -> Vec<usize> {
        let query = query.to_lowercase();
        let words: Vec<&str> = query.split_whitespace().collect();
        let found = |row: &T| {
            let texts: Vec<String> = self
                .columns
                .iter()
                .map(|column| (column.text)(row).to_lowercase())
                .collect();
            words
                .iter()
                .all(|word| texts.iter().any(|text| text.contains(word)))
        };
        let mut shown: Vec<usize> = (0..self.rows.len())
            .filter(|index| words.is_empty() || found(&self.rows[*index]))
            .collect();
        if let Some(sort) = sort
            && let Some(compare) = self
                .columns
                .get(sort.column)
                .and_then(|column| column.compare.as_ref())
        {
            // Both ways are stable, so equal rows keep their order.
            shown.sort_by(|first, second| {
                let order = compare(&self.rows[*first], &self.rows[*second]);
                if sort.descending {
                    order.reverse()
                } else {
                    order
                }
            });
        }
        shown
    }

    /// A header that sorts: up, then down, then back to the given order.
    fn header(&self, local: &Local, index: usize) -> TableColumn {
        let column = &self.columns[index];
        let mut header = TableColumn::new(column.title.clone()).flex(column.flex);
        if column.end {
            header = header.align_end();
        }
        if column.compare.is_none() {
            return header;
        }
        let sort = local.sort.get().filter(|sort| sort.column == index);
        let (glyph, spoken, next) = match sort {
            None => (None, "not sorted", Some(false)),
            Some(Sort {
                descending: false, ..
            }) => (Some(Glyph::ChevronUp), "ascending", Some(true)),
            Some(Sort {
                descending: true, ..
            }) => (Some(Glyph::ChevronDown), "descending", None),
        };
        let (signal, page) = (local.sort.clone(), local.page.clone());
        let title = column.title.clone();
        let button = Pressable::new(format!("Sort by {title}"), move |theme, state| {
            let color = if state.hovered || glyph.is_some() {
                theme.foreground
            } else {
                theme.muted_foreground
            };
            // The arrow's room is kept, so the title does not jump.
            let arrow = glyph.map_or_else(
                || SizedBox::new().width(14.0).height(14.0).into(),
                |glyph| icon(glyph, 14.0, color),
            );
            let content = Row::new([
                Text::new(title.clone()).style(Theme::label(color)).into(),
                arrow,
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
            SizedBox::new().height(24.0).child(content).into()
        })
        .semantics(move |semantics| semantics.value(spoken))
        .on_press(move || {
            signal.set(next.map(|descending| Sort {
                column: index,
                descending,
            }));
            page.set(1);
        });
        header.header(button)
    }

    /// A box that selects `rows`, all of them at once.
    fn check(selected: &Signal<BTreeSet<usize>>, label: String, rows: Vec<usize>) -> Widget {
        let now = selected.get();
        let count = rows.iter().filter(|row| now.contains(row)).count();
        let all = !rows.is_empty() && count == rows.len();
        let selected = selected.clone();
        Checkbox::new(label, Signal::new(all))
            .label_hidden(true)
            .indeterminate(count > 0 && !all)
            .on_change(move |checked| {
                let mut now = selected.get_untracked();
                for row in &rows {
                    if checked {
                        now.insert(*row);
                    } else {
                        now.remove(row);
                    }
                }
                selected.set(now);
            })
            .into()
    }

    fn table(&self, theme: &Theme, local: &Local, shown: &[usize], visible: &[usize]) -> Widget {
        let headers = (0..self.columns.len()).map(|index| self.header(local, index));
        let boxes = self.selected.as_ref().map(|selected| {
            let all = Self::check(selected, "Select all rows".into(), shown.to_vec());
            TableColumn::new("").header(all).fixed(CHECK)
        });
        let mut table = Table::new(self.label.clone(), boxes.into_iter().chain(headers));
        for index in visible {
            let row = &self.rows[*index];
            let name = self
                .columns
                .first()
                .map_or_else(String::new, |column| (column.text)(row));
            let check = self.selected.as_ref().map(|selected| {
                TableCell::from(Self::check(
                    selected,
                    format!("Select {name}"),
                    vec![*index],
                ))
            });
            let cells = self.columns.iter().map(|column| {
                column.cell.as_ref().map_or_else(
                    || TableCell::from((column.text)(row)),
                    |cell| TableCell::from(cell(row)),
                )
            });
            table = table.row(check.into_iter().chain(cells));
        }
        if !visible.is_empty() {
            return table.into();
        }
        let nothing = Text::new("No results").style(Theme::text(theme.muted_foreground));
        Column::new([
            Widget::from(table),
            Semantics::new(Padding::new(EdgeInsets::all(24.0), nothing))
                .live_region(true)
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .into()
    }

    fn build(&self, local: &Local, theme: &Theme) -> Widget {
        let shown = self.shown(&local.query.text(), local.sort.get());
        let pages = shown.len().div_ceil(self.page_size).max(1);
        let page = local.page.get().clamp(1, pages);
        let visible: Vec<usize> = shown
            .iter()
            .copied()
            .skip((page - 1) * self.page_size)
            .take(self.page_size)
            .collect();
        let mut children: Vec<Widget> = Vec::new();
        children.extend(self.search.as_ref().map(|placeholder| {
            let page = local.page.clone();
            let field = Input::new(format!("Search {}", self.label), local.query.clone())
                .placeholder(placeholder.clone())
                .on_change(move |_| {
                    page.set(1);
                });
            Align::new(
                AlignmentDirectional::CENTER_START,
                SizedBox::new().width(240.0).child(field),
            )
            .height_factor(1.0)
            .into()
        }));
        children.push(self.table(theme, local, &shown, &visible));
        let count = self.selected.as_ref().map_or_else(
            || format!("{} rows", shown.len()),
            |selected| {
                format!(
                    "{} of {} rows selected",
                    selected.get().len(),
                    self.rows.len()
                )
            },
        );
        let mut footer: Vec<Widget> = vec![
            Expanded::new(Text::new(count).style(Theme::small(theme.muted_foreground))).into(),
        ];
        if pages > 1 {
            let label = format!("{} pages", self.label);
            footer.push(Pagination::new(label, local.page.clone(), pages).into());
        }
        children.push(Row::new(footer).into());
        Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(12.0)
            .into()
    }
}

/// The width of the column of boxes.
const CHECK: f32 = 40.0;

impl<T: 'static> From<DataTable<T>> for Widget {
    fn from(value: DataTable<T>) -> Self {
        Self::with_mounted_value(
            || Local {
                query: TextEditingController::new(),
                sort: Signal::new(None),
                page: Signal::new(1),
            },
            move |local, context| value.build(local, &Theme::of(context)),
        )
    }
}
```
