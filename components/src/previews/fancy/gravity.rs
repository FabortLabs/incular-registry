use crate::ui::{
    drawing::readable,
    fancy::gravity::{Body, Gravity},
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};

const SIZE: Size = Size {
    width: 380.0,
    height: 260.0,
};

/// Down
pub fn preview() -> Widget {
    example(Offset::new(0.0, 900.0), 0.45, 0.0)
}

/// Weightless
pub fn weightless() -> Widget {
    example(Offset::ZERO, 1.0, 120.0)
}

fn example(pull: Offset, bounce: f32, push: f32) -> Widget {
    let balls = [
        ("A", 60.0, 40.0, 34.0, 0x00f8_7171),
        ("B", 150.0, 30.0, 26.0, 0x0060_a5fa),
        ("C", 240.0, 50.0, 40.0, 0x00fb_bf24),
        ("D", 320.0, 30.0, 24.0, 0x0034_d399),
        ("E", 110.0, 110.0, 30.0, 0x00a7_8bfa),
        ("F", 200.0, 130.0, 22.0, 0x00f4_72b6),
        ("G", 300.0, 130.0, 32.0, 0x0022_d3ee),
    ];
    let balls = balls.map(|(letter, x, y, radius, color)| {
        let color = hex(color);
        let style = Theme::title(readable(color)).font_size(radius * 0.8);
        let ball = Container::new()
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(radius)),
            )
            .child(Text::new(letter).style(style));
        // Out from the middle.
        let speed = Offset::new((x - 190.0) / 190.0 * push, (y - 80.0) / 50.0 * push);
        Body::new(radius, Offset::new(x, y), ball).speed(speed)
    });
    let gravity = Gravity::new(SIZE, balls).pull(pull).bounce(bounce);
    Builder::new(move |context: &BuildContext<'_>| {
        let line = Theme::of(context).border;
        Container::new()
            .foreground_decoration(BoxDecoration::new().border(Border::new(1.0, line)))
            .child(gravity.clone())
            .into()
    })
    .into()
}
