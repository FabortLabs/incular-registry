use crate::ui::{
    button::{Button, ButtonVariant},
    diceui::shortcuts_dialog::{ShortcutGroup, ShortcutsDialog},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let start = open.clone();
    let button = Button::new("Keyboard shortcuts")
        .variant(ButtonVariant::Outline)
        .on_press(move || {
            start.set(true);
        });
    let groups = [
        ShortcutGroup::new("Everywhere")
            .shortcut("Search", ["Ctrl", "K"])
            .shortcut("Settings", ["Ctrl", ","])
            .shortcut("This list", ["?"]),
        ShortcutGroup::new("Editor")
            .shortcut("Save", ["Ctrl", "S"])
            .shortcut("Find", ["Ctrl", "F"])
            .shortcut("Undo", ["Ctrl", "Z"])
            .shortcut("Do it again", ["Ctrl", "Shift", "Z"]),
    ];
    Column::new([
        Widget::from(button),
        ShortcutsDialog::new(open, groups).into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}
