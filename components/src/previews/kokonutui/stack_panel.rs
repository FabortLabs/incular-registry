use crate::ui::kokonutui::stack_panel::{StackPage, StackPanel, StackRow, StackSection};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            (
                Signal::new("System".to_owned()),
                Signal::new(true),
                Signal::new(false),
            )
        },
        |(look, sound, weekly), _| {
            let choice = |name: &str| StackRow::picks(name, look.clone());
            let pages = [
                StackPage::new(
                    "settings",
                    "Settings",
                    [
                        StackSection::new([
                            StackRow::opens("Account", "account").detail("Maya Chen"),
                            StackRow::opens("Appearance", "look").detail(look.get()),
                            StackRow::opens("Notifications", "news"),
                        ]),
                        StackSection::new([StackRow::text("Version").detail("4.2")]),
                    ],
                ),
                StackPage::new(
                    "account",
                    "Account",
                    [
                        StackSection::new([
                            StackRow::text("Name").detail("Maya Chen"),
                            StackRow::text("Email").detail("maya@example.com"),
                        ]),
                        StackSection::new([StackRow::destroys("Delete account", || {})])
                            .footer("Your projects are deleted too."),
                    ],
                ),
                StackPage::new(
                    "look",
                    "Appearance",
                    [StackSection::new(["Light", "Dark", "System"].map(choice)).title("Theme")],
                ),
                StackPage::new(
                    "news",
                    "Notifications",
                    [StackSection::new([
                        StackRow::switch("Sounds", sound.clone()),
                        StackRow::switch("Weekly summary", weekly.clone()),
                    ])],
                ),
            ];
            StackPanel::new(pages).into()
        },
    )
}
