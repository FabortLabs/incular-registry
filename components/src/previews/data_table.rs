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
