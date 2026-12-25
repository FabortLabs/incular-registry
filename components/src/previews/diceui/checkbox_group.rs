use crate::ui::diceui::checkbox_group::CheckboxGroup;
use incular::prelude::*;
use std::collections::BTreeSet;

pub fn preview() -> Widget {
    CheckboxGroup::new(
        "Tell me about",
        ["New versions", "Security problems", "Events near me"],
        Signal::new(BTreeSet::from([1])),
    )
    .description("We write once a month at most.")
    .into()
}

/// Check all
pub fn check_all() -> Widget {
    CheckboxGroup::new(
        "Folders to save",
        ["Documents", "Pictures", "Music"],
        Signal::new(BTreeSet::from([0, 2])),
    )
    .all("All folders")
    .into()
}

/// In a row
pub fn row() -> Widget {
    CheckboxGroup::new(
        "Days",
        ["Mon", "Tue", "Wed", "Thu", "Fri"],
        Signal::new(BTreeSet::from([0, 1])),
    )
    .row()
    .into()
}

/// With an error
///
/// It goes when two are checked.
pub fn error() -> Widget {
    let checked = Signal::new(BTreeSet::from([0]));
    Builder::new(move |_| {
        let error = (checked.get().len() < 2).then(|| "Choose at least two.".to_owned());
        CheckboxGroup::new("Toppings", ["Cheese", "Olives", "Basil"], checked.clone())
            .error(error)
            .into()
    })
    .into()
}
