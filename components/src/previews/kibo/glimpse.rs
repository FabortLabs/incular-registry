use crate::ui::{
    kibo::glimpse::Glimpse,
    theme::{Theme, hex},
};
use incular::{
    painting::{GradientStops, LinearGradient},
    prelude::*,
};

pub fn preview() -> Widget {
    let picture = LinearGradient::new(
        Offset::ZERO,
        Offset::new(240.0, 130.0),
        GradientStops::even(&[hex(0xea_58_0c), hex(0x78_35_0f)]),
    );
    let link = Glimpse::new(
        "Rust",
        "Rust programming language",
        "A language to build reliable and efficient software.",
    )
    .picture(Container::new().background(picture))
    .on_press(|| {});
    Builder::new(move |context| {
        let style = Theme::text(Theme::of(context).muted_foreground);
        Row::new([
            Widget::from(Text::new("It is written in").style(style.clone())),
            link.clone().into(),
            Text::new("from end to end.").style(style).into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0)
        .into()
    })
    .into()
}
