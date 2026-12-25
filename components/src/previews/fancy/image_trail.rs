use crate::ui::{
    fancy::image_trail::ImageTrail,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    let cards = [0x00fb_7185, 0x0038_bdf8, 0x00a3_e635, 0x00fb_bf24];
    let cards = cards.map(|color| {
        Container::new().width(72.0).height(96.0).decoration(
            BoxDecoration::new()
                .color(hex(color))
                .border_radius(BorderRadius::circular(10.0))
                .box_shadow(Theme::elevation()),
        )
    });
    let area = Builder::new(|context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        Container::new()
            .width(400.0)
            .height(240.0)
            .alignment(Alignment::CENTER)
            .decoration(BoxDecoration::new().border(Border::new(1.0, theme.border)))
            .child(Text::new("Wander about").style(Theme::text(theme.muted_foreground)))
            .into()
    });
    ImageTrail::new(area, cards).into()
}
