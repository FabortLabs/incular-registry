use crate::ui::{diceui::masonry::Masonry, theme::Theme};
use incular::prelude::*;

fn tiles() -> impl Iterator<Item = (f32, Widget)> {
    let heights = [1.2, 0.8, 1.5, 0.6, 1.0, 1.3, 0.7, 0.9];
    (1..).zip(heights).map(|(number, height)| {
        let tile = Builder::new(move |context| {
            let theme = Theme::of(context);
            Container::new()
                .alignment(Alignment::CENTER)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.muted)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(Text::new(format!("{number}")).style(Theme::title(theme.muted_foreground)))
                .into()
        });
        (height, tile.into())
    })
}

pub fn preview() -> Widget {
    let masonry = Masonry::new(tiles()).column(90.0);
    SizedBox::new().width(400.0).child(masonry).into()
}

/// Narrow
///
/// The same tiles get fewer columns.
pub fn narrow() -> Widget {
    let masonry = Masonry::new(tiles()).column(90.0).gap(8.0);
    SizedBox::new().width(200.0).child(masonry).into()
}
