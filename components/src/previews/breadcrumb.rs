use crate::ui::breadcrumb::Breadcrumb;
use incular::prelude::*;

pub fn preview() -> Widget {
    Breadcrumb::new("Breadcrumb", "Billing")
        .link("Home", || {})
        .link("Settings", || {})
        .into()
}

/// Long paths
///
/// They wrap where there is no more room.
pub fn long() -> Widget {
    let path = Breadcrumb::new("Path", "Marketing plan")
        .link("Documents", || {})
        .link("Projects", || {})
        .link("Website", || {})
        .link("Spring campaign", || {});
    SizedBox::new().width(300.0).child(path).into()
}
