use crate::ui::{
    bklit::sparkline::Sparkline,
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let visitors = [31.0, 34.0, 30.0, 39.0, 42.0, 48.0];
    Sparkline::new("Visitors this week", visitors)
        .size(160.0, 40.0)
        .into()
}

/// Colour
pub fn color() -> Widget {
    let errors = [22.0, 25.0, 19.0, 17.0, 14.0, 12.0];
    Sparkline::new("Errors this week", errors)
        .size(160.0, 40.0)
        .color(hex(0xdc_26_26))
        .into()
}

/// In a list
///
/// Beside the name and the latest value.
pub fn rows() -> Widget {
    let rows = [
        ("Visitors", "8,420", [31.0, 34.0, 30.0, 39.0, 42.0, 48.0]),
        ("Errors", "12", [22.0, 25.0, 19.0, 17.0, 14.0, 12.0]),
        ("Revenue", "€4,310", [38.0, 35.0, 40.0, 41.0, 39.0, 43.0]),
    ];
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let rows = rows.map(|(name, value, trend)| {
            let text = |text: &str, style| Text::new(text).style(style);
            Row::new([
                Widget::from(Expanded::new(text(
                    name,
                    Theme::text(theme.muted_foreground),
                ))),
                Sparkline::new(format!("{name} this week"), trend).into(),
                SizedBox::new()
                    .width(64.0)
                    .child(text(value, Theme::label(theme.foreground)).align(TextAlign::Right))
                    .into(),
            ])
            .spacing(16.0)
        });
        Column::new(rows)
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0)
            .into()
    })
    .into()
}
