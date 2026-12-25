//! Rows and columns of read-only data, with a header and a caption.

use super::{separator::Separator, theme::Theme};
use incular::prelude::*;

/// A column's header, width and alignment.
#[derive(Clone, Debug)]
pub struct TableColumn {
    title: String,
    header: Option<Widget>,
    flex: u32,
    width: Option<f32>,
    end: bool,
}

impl TableColumn {
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            header: None,
            flex: 1,
            width: None,
            end: false,
        }
    }

    /// Shows a widget instead of the title, such as a button that sorts.
    #[must_use]
    pub fn header(mut self, header: impl Into<Widget>) -> Self {
        self.header = Some(header.into());
        self
    }

    /// The column's share of the width. Defaults to 1.
    #[must_use]
    pub fn flex(mut self, flex: u32) -> Self {
        self.flex = flex;
        self
    }

    /// Gives the column a width of its own instead of a share.
    #[must_use]
    pub fn fixed(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// Lines the cells up at the end, for amounts.
    #[must_use]
    pub fn align_end(mut self) -> Self {
        self.end = true;
        self
    }
}

/// What a cell shows: text, or any widget.
#[derive(Clone)]
pub enum TableCell {
    Text(String),
    Widget(Widget),
}

impl From<&str> for TableCell {
    fn from(value: &str) -> Self {
        Self::Text(value.into())
    }
}

impl From<String> for TableCell {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Widget> for TableCell {
    fn from(value: Widget) -> Self {
        Self::Widget(value)
    }
}

/// A table that fills the width it is given.
#[derive(Clone)]
pub struct Table {
    label: String,
    caption: Option<String>,
    columns: Vec<TableColumn>,
    rows: Vec<Vec<TableCell>>,
}

impl Table {
    /// `label` is the accessible name.
    #[must_use]
    pub fn new(label: impl Into<String>, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        Self {
            label: label.into(),
            caption: None,
            columns: columns.into_iter().collect(),
            rows: Vec::new(),
        }
    }

    /// Adds a row with a cell per column. Missing cells stay empty and
    /// extra ones are left out.
    #[must_use]
    pub fn row<C: Into<TableCell>>(mut self, cells: impl IntoIterator<Item = C>) -> Self {
        self.rows.push(cells.into_iter().map(Into::into).collect());
        self
    }

    /// A line of text under the table.
    #[must_use]
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Lays out one cell per column.
    fn line(&self, role: SemanticRole, mut cell: impl FnMut(usize) -> Widget) -> Widget {
        let cells = self.columns.iter().enumerate().map(|(index, column)| {
            let alignment = if column.end {
                AlignmentDirectional::CENTER_END
            } else {
                AlignmentDirectional::CENTER_START
            };
            let cell = Container::new()
                .padding(EdgeInsets::symmetric(8.0, 10.0))
                .child(Align::new(alignment, cell(index)).height_factor(1.0));
            let cell = Semantics::new(cell).role(role).container(true);
            column.width.map_or_else(
                || Expanded::new(cell.clone()).flex(column.flex).into(),
                |width| Widget::from(SizedBox::new().width(width).child(cell.clone())),
            )
        });
        Semantics::new(Row::new(cells))
            .role(SemanticRole::Row)
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let mut lines = vec![self.line(SemanticRole::ColumnHeader, |index| {
            let column = &self.columns[index];
            column.header.clone().unwrap_or_else(|| {
                Text::new(column.title.clone())
                    .style(Theme::label(theme.muted_foreground))
                    .into()
            })
        })];
        for row in &self.rows {
            lines.push(Separator::horizontal().into());
            lines.push(self.line(SemanticRole::Cell, |index| {
                match row.get(index) {
                    Some(TableCell::Text(text)) => Text::new(text.clone())
                        .style(Theme::text(theme.foreground))
                        .into(),
                    Some(TableCell::Widget(widget)) => widget.clone(),
                    None => SizedBox::shrink().into(),
                }
            }));
        }
        let table = Semantics::new(Column::new(lines).main_axis_size(MainAxisSize::Min))
            .role(SemanticRole::Table)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true);
        let mut children: Vec<Widget> = vec![table.into()];
        children.extend(self.caption.as_ref().map(|caption| {
            Text::new(caption.clone())
                .style(Theme::text(theme.muted_foreground))
                .into()
        }));
        Column::new(children)
            .main_axis_size(MainAxisSize::Min)
            .spacing(12.0)
            .into()
    }
}

impl From<Table> for Widget {
    fn from(value: Table) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
