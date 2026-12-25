use crate::ui::{
    icons::lucide,
    ncdai::logos_flip::LogosFlip,
    theme::Theme,
    vector::{Vector, vector},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let logo = |icon: Vector, name: &'static str| {
        Widget::from(Builder::new(move |context| {
            let color = Theme::of(context).muted_foreground;
            Row::new([
                vector(icon, 18.0, color),
                Text::new(name).style(Theme::label(color)).into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
            .into()
        }))
    };
    LogosFlip::new(
        3,
        [
            logo(lucide::ROCKET, "Orbit"),
            logo(lucide::LEAF, "Fern"),
            logo(lucide::ZAP, "Volt"),
            logo(lucide::HEXAGON, "Hive"),
            logo(lucide::COFFEE, "Brew"),
            logo(lucide::COMPASS, "North"),
        ],
    )
    .into()
}
