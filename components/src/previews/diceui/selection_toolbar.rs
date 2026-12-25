use crate::ui::{
    diceui::selection_toolbar::{SelectionAction, SelectionToolbar},
    theme::Theme,
};
use incular::prelude::*;

/// Select some of the text.
pub fn preview() -> Widget {
    let done = Signal::new(String::new());
    let action = |name: &'static str| {
        let done = done.clone();
        SelectionAction::new(name, move |text| {
            done.set(format!("{name}: {text}"));
        })
    };
    let actions = [action("Quote"), action("Comment"), action("Translate")];
    let text = Builder::new(|context| {
        let text = "The Analytical Engine has no pretensions whatever to originate anything. \
                    It can do whatever we know how to order it to perform.";
        let style = Theme::text(Theme::of(context).foreground);
        Text::new(text).style(style).into()
    });
    let result = Builder::new(move |context| {
        let style = Theme::small(Theme::of(context).muted_foreground);
        Text::new(done.get()).style(style).into()
    });
    let toolbar = SelectionToolbar::new(
        Padding::new(EdgeInsets::only(0.0, 48.0, 0.0, 0.0), text),
        actions,
    );
    let parts = [Widget::from(toolbar), result.into()];
    let parts = Column::new(parts)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(16.0);
    SizedBox::new().width(360.0).child(parts).into()
}
