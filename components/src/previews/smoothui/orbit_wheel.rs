use crate::ui::smoothui::orbit_wheel::OrbitWheel;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |chosen, _| {
            let colors = [
                ("Coral", Color::rgba(251, 113, 133, 255)),
                ("Amber", Color::rgba(251, 191, 36, 255)),
                ("Lime", Color::rgba(163, 230, 53, 255)),
                ("Mint", Color::rgba(52, 211, 153, 255)),
                ("Sky", Color::rgba(56, 189, 248, 255)),
                ("Iris", Color::rgba(129, 140, 248, 255)),
                ("Plum", Color::rgba(192, 132, 252, 255)),
                ("Slate", Color::rgba(100, 116, 139, 255)),
            ];
            let colors = colors.map(|(name, color)| {
                let dot = Container::new().decoration(
                    BoxDecoration::new()
                        .color(color)
                        .border_radius(BorderRadius::circular(26.0)),
                );
                (name, dot)
            });
            OrbitWheel::new("Colour", colors, chosen.clone())
                .size(280.0, 48.0)
                .into()
        },
    )
}
