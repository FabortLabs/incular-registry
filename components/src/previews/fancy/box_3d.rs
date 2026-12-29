use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    drawing::readable,
    fancy::box_3d::{Box3d, BoxSide},
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Offset::new(-0.25, 0.4)),
        |view, _| {
            let side = |name: &str, color: u32| {
                let color = hex(color);
                let style = Theme::title(readable(color)).font_size(20.0);
                Container::new()
                    .color(color)
                    .alignment(Alignment::CENTER)
                    .child(Text::new(name.to_owned()).style(style))
                    .into()
            };
            let sides = [
                side("Front", 0x00f8_7171),
                side("Back", 0x00fb_bf24),
                side("Left", 0x0034_d399),
                side("Right", 0x0060_a5fa),
                side("Top", 0x00a7_8bfa),
                side("Bottom", 0x00f4_72b6),
            ];
            let size = Size::new(170.0, 130.0);
            let cube = Box3d::new("Parcel", size, 110.0, sides, view.clone());
            let buttons = [
                ("Front", BoxSide::Front),
                ("Back", BoxSide::Back),
                ("Top", BoxSide::Top),
            ];
            let buttons = buttons.map(|(name, side)| {
                let view = view.clone();
                Button::new(name)
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Small)
                    .on_press(move || {
                        view.set(side.view());
                    })
            });
            let buttons = Row::new(buttons)
                .main_axis_size(MainAxisSize::Min)
                .spacing(8.0);
            Column::new([Widget::from(cube), buttons.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(72.0)
                .into()
        },
    )
}
