use crate::ui::{
    badge::{Badge, BadgeVariant},
    table::{Table, TableCell, TableColumn},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let status = |text: &str, variant| -> TableCell {
        Widget::from(Badge::new(text).variant(variant)).into()
    };
    Table::new(
        "Invoices",
        [
            TableColumn::new("Invoice"),
            TableColumn::new("Status"),
            TableColumn::new("Amount").align_end(),
        ],
    )
    .row([
        "INV-001".into(),
        status("Paid", BadgeVariant::Secondary),
        "$250.00".into(),
    ])
    .row([
        "INV-002".into(),
        status("Overdue", BadgeVariant::Destructive),
        "$1,150.00".into(),
    ])
    .row([
        "INV-003".into(),
        status("Draft", BadgeVariant::Outline),
        "$90.00".into(),
    ])
    .caption("Your latest invoices.")
    .into()
}

/// Text only
pub fn text() -> Widget {
    Table::new(
        "Planets",
        [
            TableColumn::new("Planet"),
            TableColumn::new("Moons").align_end(),
        ],
    )
    .row(["Earth", "1"])
    .row(["Mars", "2"])
    .into()
}

/// Column widths
///
/// `fixed` is in pixels. The others share what is left, by their `flex`.
pub fn widths() -> Widget {
    Table::new(
        "Files",
        [
            TableColumn::new("Name").flex(2),
            TableColumn::new("Kind"),
            TableColumn::new("Size").fixed(80.0).align_end(),
        ],
    )
    .row(["Annual report", "PDF", "2.4 MB"])
    .row(["Notes", "Text", "3 KB"])
    .into()
}
