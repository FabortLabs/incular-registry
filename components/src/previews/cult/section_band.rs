use crate::ui::{
    cult::section_band::{BandShape, SectionBand},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let color = theme.primary;
        let text = Text::new("A section of its own")
            .style(Theme::title(theme.primary_foreground))
            .align(TextAlign::Center);
        let middle = Container::new()
            .color(color)
            .padding(EdgeInsets::symmetric(16.0, 32.0))
            .child(text);
        Column::new([
            SectionBand::new(BandShape::Slope).color(color).into(),
            Widget::from(middle),
            SectionBand::new(BandShape::Slope)
                .color(color)
                .flipped()
                .mirrored()
                .into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .into()
    })
    .into()
}

/// Shapes
pub fn shapes() -> Widget {
    let shapes = [
        BandShape::Ramp,
        BandShape::Valley,
        BandShape::Tab,
        BandShape::Castle(7),
        BandShape::Zigzag(12),
        BandShape::Stairs(6),
        BandShape::Pyramid(4),
        BandShape::Waves(5),
    ];
    Column::new(shapes.map(|shape| SectionBand::new(shape).height(32.0)))
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(16.0)
        .into()
}

/// Line
pub fn line() -> Widget {
    Builder::new(|context| {
        SectionBand::new(BandShape::Tab)
            .line(Theme::of(context).muted_foreground)
            .into()
    })
    .into()
}
