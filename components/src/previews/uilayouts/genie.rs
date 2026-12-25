use crate::ui::{
    button::{Button, ButtonVariant},
    theme::{Theme, hex},
    uilayouts::genie::Genie,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(true);
    let size = Size::new(340.0, 200.0);
    let shut = open.clone();
    let window = Builder::new(move |context| {
        let theme = Theme::of(context);
        let shut = shut.clone();
        let bar = Row::new([Text::new("Notes").style(Theme::label(theme.card_foreground))]);
        let close = Button::new("Minimise")
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                shut.set(false);
            });
        let words = Text::new("Press the button and watch it go into the dock.")
            .style(Theme::text(theme.muted_foreground));
        let parts = Column::new([
            Widget::from(bar),
            words.into(),
            Spacer::new().into(),
            close.into(),
        ])
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(8.0);
        Container::new()
            .padding(EdgeInsets::all(20.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(12.0)),
            )
            .child(parts)
            .into()
    });
    let genie = Genie::new(window, size, open.clone()).dock(170.0, 44.0, 24.0);
    let back = Button::icon("Notes", |_| {
        Container::new()
            .width(20.0)
            .height(20.0)
            .decoration(
                BoxDecoration::new()
                    .color(hex(0xf5_9e_0b))
                    .border_radius(BorderRadius::circular(5.0)),
            )
            .into()
    })
    .variant(ButtonVariant::Outline)
    .on_press(move || {
        open.update(|open| *open = !*open);
    });
    Column::new([Widget::from(genie), back.into()])
        .main_axis_size(MainAxisSize::Min)
        .into()
}
