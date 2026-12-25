use crate::ui::{
    menu::{MenuEntry, MenuItem},
    menubar::{Menubar, MenubarMenu},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Menubar::new(
        "Main menu",
        [
            MenubarMenu::new(
                "File",
                [
                    MenuItem::new("New window", || {}).shortcut("Ctrl+N").into(),
                    MenuItem::new("Open", || {}).shortcut("Ctrl+O").into(),
                    MenuEntry::Separator,
                    MenuItem::new("Print", || {}).shortcut("Ctrl+P").into(),
                ],
            ),
            MenubarMenu::new(
                "Edit",
                [
                    MenuItem::new("Undo", || {}).shortcut("Ctrl+Z"),
                    MenuItem::new("Redo", || {}).enabled(false),
                ],
            ),
            MenubarMenu::new(
                "View",
                [MenuItem::new("Full screen", || {}).shortcut("F11")],
            ),
        ],
    )
    .into()
}
