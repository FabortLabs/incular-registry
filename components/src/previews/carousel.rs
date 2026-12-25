use crate::ui::{carousel::Carousel, theme::Theme};
use incular::{prelude::*, widgets::BuildContext};

fn slide(text: &'static str) -> impl Fn(&BuildContext<'_>) -> Widget {
    move |context| {
        let theme = Theme::of(context);
        Container::new()
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new(text).style(Theme::title(theme.foreground)))
            .into()
    }
}

pub fn preview() -> Widget {
    let carousel = Carousel::new("Tour", Signal::new(0))
        .height(160.0)
        .slide(slide("Create a project"))
        .slide(slide("Invite your team"))
        .slide(slide("Ship it"));
    Container::new().width(320.0).child(carousel).into()
}

/// One big slide
///
/// As wide as its parent, and as high as you say.
pub fn high() -> Widget {
    Carousel::new("Highlights", Signal::new(0))
        .height(220.0)
        .slide(slide("Mountains"))
        .slide(slide("Forests"))
        .into()
}
