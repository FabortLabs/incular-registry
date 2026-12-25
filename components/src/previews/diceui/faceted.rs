use crate::ui::diceui::faceted::{FacetOption, Faceted};
use incular::prelude::*;
use std::collections::BTreeSet;

fn status(chosen: Signal<BTreeSet<usize>>) -> Faceted {
    let options = [
        FacetOption::new("Backlog").count(12),
        FacetOption::new("In progress").count(4),
        FacetOption::new("In review").count(3),
        FacetOption::new("Done").count(48),
    ];
    Faceted::new("Status", chosen, options)
}

pub fn preview() -> Widget {
    status(Signal::new(BTreeSet::from([1, 2]))).into()
}

/// Counted
///
/// When more are chosen than there is room for.
pub fn counted() -> Widget {
    status(Signal::new(BTreeSet::from([0, 1, 2]))).into()
}

/// Only one
pub fn one() -> Widget {
    let options = ["Low", "Medium", "High"].map(FacetOption::new);
    Faceted::new("Priority", Signal::new(BTreeSet::from([2])), options)
        .one()
        .into()
}
