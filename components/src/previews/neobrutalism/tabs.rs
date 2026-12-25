use crate::ui::{neobrutalism::tabs::Tabs, theme::Theme};
use incular::prelude::*;

fn page(text: &'static str) -> Widget {
    Builder::new(move |context| {
        let color = Theme::of(context).foreground;
        Text::new(text).style(Theme::text(color)).into()
    })
    .into()
}

pub fn preview() -> Widget {
    Tabs::new("Account", Signal::new(0))
        .tab("Profile", || page("Your name and your picture."))
        .tab("Password", || page("At least twelve letters, please."))
        .tab("Bills", || page("Nothing to pay this month."))
        .into()
}
