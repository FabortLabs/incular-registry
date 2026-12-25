use crate::ui::{
    button::Button,
    smoothui::wipe::{Opening, Wipe},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    show(Opening::Circle)
}

/// Blinds
pub fn blinds() -> Widget {
    show(Opening::Blinds(9))
}

/// Slant
pub fn slant() -> Widget {
    show(Opening::Slant)
}

/// Squares
pub fn squares() -> Widget {
    show(Opening::Squares)
}

fn show(opening: Opening) -> Widget {
    let place = Signal::new(0);
    Builder::new(move |_| {
        let scenes = [
            ("Harbour", 0x0e_74_90),
            ("Forest", 0x14_53_2d),
            ("Desert", 0xb4_53_09),
        ];
        let now = place.get();
        let (name, color) = scenes[now % scenes.len()];
        let title = Text::new(name).style(
            Theme::label(Color::WHITE)
                .font_size(28.0)
                .line_height(Some(1.2)),
        );
        let scene = Container::new().color(hex(color)).child(Center::new(title));
        let next = place.clone();
        let next = Button::new("Next").on_press(move || {
            next.set((now + 1) % scenes.len());
        });
        let stage = SizedBox::new()
            .width(360.0)
            .height(200.0)
            .child(ClipRRect::new(12.0, Wipe::new(now, scene).opening(opening)));
        Column::new([Widget::from(stage), next.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}
