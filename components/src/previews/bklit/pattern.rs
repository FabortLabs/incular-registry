use crate::ui::{
    bklit::pattern::{Pattern, PatternFill},
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let patterns = [
        (Pattern::Rising, "Rising"),
        (Pattern::Falling, "Falling"),
        (Pattern::Crossed, "Crossed"),
        (Pattern::Horizontal, "Horizontal"),
        (Pattern::Vertical, "Vertical"),
        (Pattern::Grid, "Grid"),
        (Pattern::Dots, "Dots"),
        (Pattern::Rings, "Rings"),
        (Pattern::Waves, "Waves"),
        (Pattern::Hexagons, "Hexagons"),
    ];
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let round = BorderRadius::circular(10.0);
        let tiles = patterns.map(|(pattern, name)| {
            let tile = Container::new()
                .width(76.0)
                .height(76.0)
                .color(theme.muted)
                .child(PatternFill::new(pattern).gap(10.0));
            Column::new([
                Widget::from(ClipRRect::new(round, tile)),
                Text::new(name)
                    .style(Theme::small(theme.muted_foreground))
                    .into(),
            ])
            .main_axis_size(MainAxisSize::Min)
            .spacing(6.0)
        });
        Wrap::new(tiles).spacing(12.0).run_spacing(16.0).into()
    })
    .into()
}
