use crate::ui::{button::Button, smoothui::filament_timer::FilamentTimer};
use incular::prelude::*;

pub fn preview() -> Widget {
    let (seconds, running) = (Signal::new(74), Signal::new(true));
    let timer = FilamentTimer::new("Recording", seconds, running.clone());
    let button = Builder::new(move |_| {
        let (on, signal) = (running.get(), running.clone());
        Button::new(if on { "Pause" } else { "Go on" })
            .on_press(move || {
                signal.set(!on);
            })
            .into()
    });
    Row::new([Widget::from(timer), button.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
