use crate::ui::{command::Command, option_list::ListOption};
use incular::prelude::*;

pub fn preview() -> Widget {
    let last = Signal::new("");
    let action = |group: &str, label: &'static str, keys: &str| {
        let last = last.clone();
        ListOption {
            group: Some(group.into()),
            hint: Some(keys.into()),
            ..ListOption::new(label, move || {
                last.set(label);
            })
        }
    };
    Command::new(
        "Commands",
        [
            action("File", "New file", "Ctrl N"),
            action("File", "Open folder", "Ctrl O"),
            action("View", "Toggle sidebar", "Ctrl B"),
            action("View", "Zoom in", "Ctrl +"),
        ],
    )
    .placeholder("Type a command")
    .into()
}

/// Without groups
///
/// `empty` is what it says when nothing fits.
pub fn plain() -> Widget {
    Command::new(
        "Go to",
        ["Inbox", "Calendar", "Settings"].map(|page| ListOption::new(page, || {})),
    )
    .placeholder("Where to?")
    .empty("No such page.")
    .into()
}
