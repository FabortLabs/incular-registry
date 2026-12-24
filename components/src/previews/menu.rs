use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    menu::{Menu, MenuEntry, MenuItem},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let trigger = Button::new("File")
        .variant(ButtonVariant::Outline)
        .trailing(|color| icon(Glyph::ChevronDown, 16.0, color));
    Menu::new(
        trigger,
        [
            MenuEntry::Label("Document".into()),
            MenuItem::new("Rename", || {}).shortcut("F2").into(),
            MenuItem::new("Duplicate", || {}).shortcut("Ctrl+D").into(),
            MenuItem::new("Share", || {}).enabled(false).into(),
            MenuEntry::Separator,
            MenuItem::new("Delete", || {}).destructive().into(),
        ],
    )
    .into()
}
