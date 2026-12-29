use crate::ui::{
    cult::halo::Halo,
    input::Input,
    progress::Progress,
    switch::Switch,
    theme::{Theme, hex},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let on = Signal::new(true);
    let shown = on.clone();
    let field = Builder::new(move |_| {
        let field = Input::new("Prompt", TextEditingController::with_text("A quiet harbor"));
        Halo::new(shown.get(), field).into()
    });
    Column::new([Widget::from(field), Switch::new("Halo", on).into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(20.0)
        .into()
}

/// Around a card
pub fn card() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let title = Text::new("Building your site").style(Theme::label(theme.foreground));
        let card = Container::new()
            .padding(EdgeInsets::all(16.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.background)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(14.0)),
            )
            .child(
                Column::new([Widget::from(title), Progress::new("Build", 0.6).into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(12.0),
            );
        Halo::new(true, card).radius(14.0).into()
    })
    .into()
}

/// Colors
pub fn colors() -> Widget {
    let field = Input::new("Search", TextEditingController::new()).placeholder("Search");
    let colors = [0x22_c5_5e, 0xa3_e6_35, 0x14_b8_a6].map(hex);
    Halo::new(true, field).colors(colors).into()
}
