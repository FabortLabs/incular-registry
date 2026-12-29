use crate::ui::{
    kokonutui::account_menu::{Account, AccountMenu, Presence},
    theme_switcher::ThemeChoice,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let presence = Signal::new(Presence::Online);
            let said = Signal::new(String::new());
            (
                Signal::new(0),
                presence,
                Signal::new(ThemeChoice::System),
                said,
            )
        },
        |(current, presence, theme, said), _| {
            let accounts = [
                Account::new("Maya Chen", "maya@northside.com").plan("Pro"),
                Account::new("Northside Roasters", "team@northside.com").plan("Team"),
                Account::new("Maya at home", "maya@example.com"),
            ];
            let say = |text: &'static str| {
                let said = said.clone();
                move || {
                    said.set(text.into());
                }
            };
            let menu = AccountMenu::new(
                accounts,
                current.clone(),
                presence.clone(),
                theme.clone(),
                say("Signed out"),
            )
            .item("Profile", "", say("Profile"))
            .item("Settings", "Ctrl ,", say("Settings"))
            .item("Billing", "", say("Billing"))
            .on_add(say("Add an account"));
            Column::new([Widget::from(menu), Text::new(said.get()).into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(16.0)
                .into()
        },
    )
}
