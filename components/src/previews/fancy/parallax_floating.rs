use crate::ui::{
    fancy::parallax_floating::ParallaxFloating,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Builder::new(|context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        let square = |x: f32, y: f32, depth: f32, color: u32| {
            let side = depth.mul_add(48.0, 32.0);
            let square = Container::new().width(side).height(side).decoration(
                BoxDecoration::new()
                    .color(hex(color))
                    .border_radius(BorderRadius::circular(side / 5.0)),
            );
            (Offset::new(x, y), depth, square.into())
        };
        let title = Container::new()
            .width(400.0)
            .alignment(Alignment::CENTER)
            .child(Text::new("Far and near").style(Theme::title(theme.foreground)));
        ParallaxFloating::new(
            Size::new(400.0, 240.0),
            [
                square(40.0, 30.0, 0.3, 0x0093_c5fd),
                square(300.0, 20.0, 1.0, 0x00fb_7185),
                square(20.0, 150.0, 0.8, 0x00fb_bf24),
                square(320.0, 170.0, 0.4, 0x0086_efac),
                square(180.0, 180.0, 0.15, 0x00c4_b5fd),
                (Offset::new(0.0, 100.0), -0.3, title.into()),
            ],
        )
        .into()
    })
    .into()
}
