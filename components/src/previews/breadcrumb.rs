use crate::ui::breadcrumb::Breadcrumb;
use incular::prelude::*;

pub fn preview() -> Widget {
    Breadcrumb::new("Breadcrumb", "Invoices")
        .link("Home", || {})
        .link("Settings", || {})
        .link("Billing", || {})
        .into()
}
