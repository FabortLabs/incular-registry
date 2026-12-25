use crate::ui::{
    kokonutui::page_flip::PageFlip,
    theme::{Theme, hex},
};
use incular::{prelude::*, widgets::BuildContext};

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(0),
        |open, context: &BuildContext<'_>| {
            let theme = Theme::of(context);
            let page = |title: &str, text: &str, color: Color| {
                let square = Container::new().height(70.0).decoration(
                    BoxDecoration::new()
                        .color(color)
                        .border_radius(BorderRadius::circular(6.0)),
                );
                let words = Column::new([
                    square.into(),
                    Widget::from(Text::new(title).style(Theme::label(theme.card_foreground))),
                    Text::new(text)
                        .style(Theme::small(theme.muted_foreground))
                        .into(),
                ])
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(8.0);
                Container::new().padding(EdgeInsets::all(16.0)).child(words)
            };
            let pages = [
                page(
                    "Spring",
                    "Seeds go out as soon as the frost is gone.",
                    hex(0x0086_efac),
                ),
                page(
                    "Peas",
                    "They climb whatever you give them.",
                    hex(0x0022_c55e),
                ),
                page(
                    "Summer",
                    "Water early, or late, never at noon.",
                    hex(0x00fd_e047),
                ),
                page("Tomatoes", "Pinch out the side shoots.", hex(0x00ef_4444)),
                page(
                    "Autumn",
                    "Leave the leaves where they fall.",
                    hex(0x00fb_923c),
                ),
                page(
                    "Garlic",
                    "One clove now is a bulb in July.",
                    hex(0x00d8_b4fe),
                ),
            ];
            PageFlip::new("Garden book", Size::new(190.0, 220.0), open.clone(), pages).into()
        },
    )
}
