use crate::ui::{diceui::fps::Fps, theme::Theme};
use incular::prelude::*;

/// In a corner of the app.
pub fn preview() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let page = Text::new("Your app").style(Theme::text(theme.muted_foreground));
        let page = Container::new()
            .width(340.0)
            .height(180.0)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Center::new(page));
        let meter = Positioned::new(Fps::new()).right(10.0).top(10.0);
        Stack::new([page.into(), Widget::from(meter)]).into()
    })
    .into()
}
