use crate::ui::{
    badge::{Badge, BadgeVariant},
    data_table::{DataColumn, DataTable},
};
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

/// Rows of data
///
/// Without a search field or selection. Every row is on one page.
pub fn plain() -> Widget {
    let columns = [
        DataColumn::new("City", |(city, _): &(&str, u32)| (*city).to_owned()),
        DataColumn::new("People", |(_, people): &(&str, u32)| people.to_string()).align_end(),
    ];
    let cities = [("Lisbon", 545_000), ("Porto", 232_000), ("Braga", 193_000)];
    DataTable::new("Cities", columns, cities).into()
}

/// Sorting
///
/// A column with `sort_by` sorts when its title is pressed, and the other way
/// when it is pressed again.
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

/// Your own cells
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
