use crate::ui::{smoothui::folder_tabs::FolderTabs, theme::Theme};
use incular::prelude::*;

fn page(title: &'static str, words: &'static str) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Column::new([
            Text::new(title).style(Theme::title(theme.foreground)),
            Text::new(words).style(Theme::text(theme.muted_foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(6.0)
        .into()
    })
    .into()
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(1),
        |chosen, _| {
            FolderTabs::new("Trip", chosen.clone())
                .page("Flights", || {
                    page("Oslo to Porto", "TP 751, on 4 June at 07:35.")
                })
                .page("Hotel", || {
                    page("Casa do Rio", "Three nights, with breakfast.")
                })
                .page("Notes", || {
                    page("Do not forget", "The charger and the red scarf.")
                })
                .into()
        },
    )
}
