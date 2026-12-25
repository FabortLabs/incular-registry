use crate::ui::toolui::preferences_panel::{Preference, PreferencesPanel};
use incular::prelude::*;

pub fn preview() -> Widget {
    PreferencesPanel::new(
        "Notifications",
        [
            Preference::switch("Mentions", "When someone writes your name.", true),
            Preference::switch("Weekly report", "On Mondays, by e-mail.", false),
            Preference::choice(
                "Quiet hours",
                "Nothing makes a sound then.",
                ["Never", "At night", "On weekends"],
                1,
            ),
        ],
        |_| {},
    )
    .into()
}
