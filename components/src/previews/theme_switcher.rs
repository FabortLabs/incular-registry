use crate::ui::{
    card::Card,
    theme_switcher::{ThemeChoice, ThemeSwitcher},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let choice = Signal::new(ThemeChoice::System);
    // An app does this once, around everything.
    Builder::new(move |context| {
        let theme = choice.get().theme(context);
        theme.scope(
            Card::new()
                .title("Appearance")
                .description("How the app looks on this device.")
                .child(ThemeSwitcher::new(choice.clone())),
        )
    })
    .into()
}
