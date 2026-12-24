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
