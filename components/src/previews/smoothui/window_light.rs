use crate::ui::{button::Button, smoothui::window_light::WindowLight, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(true);
    Builder::new(move |_| {
        let (on, signal) = (open.get(), open.clone());
        let title = Text::new("Late afternoon").style(
            Theme::label(Color::WHITE)
                .font_size(26.0)
                .line_height(Some(1.2)),
        );
        let button = Button::new(if on {
            "Close the blind"
        } else {
            "Open the blind"
        });
        let button = button.on_press(move || {
            signal.set(!on);
        });
        let inside = Column::new([Widget::from(title), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        WindowLight::new(inside)
            .open(if on { 0.6 } else { 0.0 })
            .into()
    })
    .into()
}
