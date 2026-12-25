use crate::ui::{
    motionprimitives::{animated_group::Entrance, in_view::InView},
    scroll_area::ScrollArea,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};

const DAYS: [(&str, &str); 6] = [
    ("Monday", "Seeds in the ground"),
    ("Tuesday", "Rain, all of it"),
    ("Wednesday", "The first green"),
    ("Thursday", "Snails"),
    ("Friday", "Fewer snails"),
    ("Saturday", "Soup"),
];

/// Rise on scroll
pub fn preview() -> Widget {
    example(Entrance::Rise)
}

/// Grow on scroll
pub fn grow() -> Widget {
    example(Entrance::Grow)
}

fn example(entrance: Entrance) -> Widget {
    Builder::new(move |context: &BuildContext<'_>| {
        let theme = Theme::of(context);
        let cards = DAYS.map(|(day, news)| {
            let words = Column::new([
                Text::new(day).style(Theme::label(theme.card_foreground)),
                Text::new(news).style(Theme::text(theme.muted_foreground)),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .main_axis_size(MainAxisSize::Min)
            .spacing(4.0);
            let card = Container::new()
                .width(300.0)
                .padding(EdgeInsets::all(20.0))
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius)),
                )
                .child(words);
            InView::new(card).entrance(entrance)
        });
        let cards = Column::new(cards)
            .main_axis_size(MainAxisSize::Min)
            .spacing(16.0);
        SizedBox::new()
            .width(340.0)
            .height(240.0)
            .child(ScrollArea::new(cards))
            .into()
    })
    .into()
}
