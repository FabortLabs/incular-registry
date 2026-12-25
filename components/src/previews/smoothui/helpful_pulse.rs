use crate::ui::smoothui::helpful_pulse::HelpfulPulse;
use incular::prelude::*;

pub fn preview() -> Widget {
    HelpfulPulse::new("Was this helpful?", |_| {}).into()
}
