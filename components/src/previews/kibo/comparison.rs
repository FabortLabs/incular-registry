use crate::ui::kibo::comparison::Comparison;
use incular::prelude::*;

pub fn preview() -> Widget {
    let photo = |colors: [Color; 2]| {
        let hills = Container::new().height(110.0).color(colors[1]);
        Container::new()
            .color(colors[0])
            .alignment(Alignment::BOTTOM_CENTER)
            .child(hills)
    };
    let before = photo([
        Color::rgba(203, 213, 225, 255),
        Color::rgba(71, 85, 105, 255),
    ]);
    let after = photo([
        Color::rgba(125, 211, 252, 255),
        Color::rgba(22, 163, 74, 255),
    ]);
    let position = Signal::new(0.5);
    let comparison = Comparison::new("Compare the colours", position, before, after);
    SizedBox::new()
        .width(360.0)
        .height(220.0)
        .child(comparison)
        .into()
}
