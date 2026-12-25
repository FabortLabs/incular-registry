use crate::ui::react95::{
    checkbox::Checkbox,
    tabs::{Tab, Tabs},
    window::Window,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let clock = Signal::new(true);
    let tabs = [
        Tab::new("general", "General", move || {
            Checkbox::new("Show the clock", clock.clone()).into()
        }),
        Tab::new("programs", "Programs", || Text::new("3 programs").into()),
        Tab::new("about", "About", || Text::new("Version 4").into()),
    ];
    Window::new(
        "Taskbar",
        Tabs::new("Taskbar settings", Signal::new("general"), tabs),
    )
    .into()
}
