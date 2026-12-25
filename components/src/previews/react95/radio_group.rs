use crate::ui::react95::{radio_group::RadioGroup, window::Window};
use incular::prelude::*;

pub fn preview() -> Widget {
    let options = [
        ("off", "Shut down the computer"),
        ("restart", "Restart the computer"),
        ("sign out", "Sign in as someone else"),
    ];
    let group = RadioGroup::new("What to do", Signal::new("off"), options);
    Window::new("Shut down", group).into()
}
