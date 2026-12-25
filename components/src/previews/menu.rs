use crate::ui::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    menu::{Menu, MenuEntry, MenuItem},
    popup::PopupAlign,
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

/// Plain actions
pub fn basic() -> Widget {
    Menu::new(
        Button::new("Account").variant(ButtonVariant::Outline),
        [
            MenuItem::new("Profile", || {}),
            MenuItem::new("Billing", || {}),
            MenuItem::new("Sign out", || {}),
        ],
    )
    .into()
}

/// Shortcuts
///
/// It only shows them: your app listens for the keys.
pub fn shortcuts() -> Widget {
    Menu::new(
        Button::new("Edit").variant(ButtonVariant::Outline),
        [
            MenuItem::new("Undo", || {}).shortcut("Ctrl+Z"),
            MenuItem::new("Redo", || {}).shortcut("Ctrl+Y"),
        ],
    )
    .into()
}

/// Aligned to the end
pub fn aligned() -> Widget {
    Menu::new(
        Button::icon("More", |color| icon(Glyph::Ellipsis, 16.0, color))
            .variant(ButtonVariant::Outline),
        [
            MenuItem::new("Rename", || {}),
            MenuItem::new("Delete", || {}).destructive(),
        ],
    )
    .align(PopupAlign::End)
    .into()
}
