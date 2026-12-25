use crate::ui::{
    cult::watch::Watch,
    now::now,
    theme::{Theme, hex},
};
use incular::prelude::*;

/// With the time of now on it.
fn face() -> Widget {
    let face = now(|now| {
        let minutes = now.local().div_euclid(60);
        let time = format!("{:02}\n{:02}", minutes.div_euclid(60) % 24, minutes % 60);
        let style = Theme::title(hex(0x00fd_ba74))
            .font_size(52.0)
            .line_height_absolute(54.0)
            .font_features("\"tnum\"");
        Text::new(time).style(style).align(TextAlign::Center).into()
    });
    Container::new()
        .color(Color::BLACK)
        .child(Center::new(face))
        .into()
}

pub fn preview() -> Widget {
    Watch::new(face()).into()
}

/// Band
pub fn band() -> Widget {
    Watch::new(face()).width(130.0).band(hex(0x33_41_55)).into()
}
