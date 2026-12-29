use crate::ui::{
    fancy::scroll_swap::ScrollSwap,
    scroll_area::ScrollArea,
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(ScrollController::new, |scroll, context| {
        let theme = Theme::of(context);
        let words = [
            ("Scroll", 0x00f4_3f5e),
            ("and the", 0x00f9_7316),
            ("words", 0x0022_c55e),
            ("roll over", 0x003b_82f6),
        ];
        let words = words.into_iter().zip([0.0, 50.0, 100.0, 150.0]);
        let words = words.map(|((word, color), from)| {
            ScrollSwap::new(word, scroll.clone(), from, from + 70.0).next(hex(color))
        });
        let words = Column::new(words)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0);
        let hint = Text::new("Scroll down").style(Theme::small(theme.muted_foreground));
        let content = Column::new([Widget::from(hint), words.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(100.0);
        let content = Padding::new(EdgeInsets::only(24.0, 24.0, 24.0, 90.0), content);
        SizedBox::new()
            .width(360.0)
            .height(260.0)
            .child(ScrollArea::new(content).controller(scroll.clone()))
            .into()
    })
}
