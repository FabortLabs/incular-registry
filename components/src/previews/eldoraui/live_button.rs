use crate::ui::eldoraui::live_button::LiveButton;
use incular::prelude::*;

pub fn preview() -> Widget {
    LiveButton::new("Watch the talk", || {}).into()
}
