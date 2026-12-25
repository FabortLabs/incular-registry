use crate::ui::{eldoraui::tablet::Tablet, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Tablet::new(screen()).into()
}

/// Upright
pub fn upright() -> Widget {
    Tablet::new(screen()).width(230.0).upright(true).into()
}

fn screen() -> Widget {
    Builder::new(|context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        let words = Column::new([
            Text::new("Tuesday").style(Theme::small(theme.muted_foreground)),
            Text::new("Nothing planned").style(Theme::title(theme.foreground)),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(4.0);
        Container::new()
            .color(theme.background)
            .child(Center::new(words))
            .into()
    })
    .into()
}
