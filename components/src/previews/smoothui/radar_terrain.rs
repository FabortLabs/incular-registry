use crate::ui::{smoothui::radar_terrain::RadarTerrain, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let title = Text::new("Sector 7").style(
        Theme::label(Color::WHITE)
            .font_size(28.0)
            .line_height(Some(1.2)),
    );
    RadarTerrain::new(title).into()
}
