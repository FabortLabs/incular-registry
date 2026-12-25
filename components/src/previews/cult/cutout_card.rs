use crate::ui::{
    cult::cutout_card::CutoutCard,
    icon::{Glyph, icon},
    pressable::Pressable,
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let words = Builder::new(|context| {
        let theme = Theme::of(context);
        let words = Column::new([
            Text::new("Night train").style(Theme::title(theme.card_foreground)),
            Text::new("Fall asleep in one city and wake up in another.")
                .style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(4.0);
        Container::new()
            .width(280.0)
            .height(180.0)
            .padding(EdgeInsets::all(20.0))
            .child(Align::new(Alignment::TOP_LEFT, words))
            .into()
    });
    let go = Pressable::new("Open night train", |theme, state| {
        let color = if state.hovered {
            theme.primary
        } else {
            theme.foreground
        };
        Container::new()
            .decoration(
                BoxDecoration::new()
                    .color(color)
                    .border_radius(BorderRadius::circular(24.0)),
            )
            .child(Center::new(icon(
                Glyph::ChevronRight,
                20.0,
                theme.background,
            )))
            .into()
    })
    .radius(24.0)
    .on_press(|| {});
    CutoutCard::new(words, go).into()
}
