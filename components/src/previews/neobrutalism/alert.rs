use crate::ui::neobrutalism::alert::Alert;
use incular::prelude::*;

pub fn preview() -> Widget {
    Column::new([
        Alert::new("Heads up!", "You can add components to your app."),
        Alert::new("Something broke", "The upload stopped half way.").destructive(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .cross_axis_alignment(CrossAxisAlignment::Stretch)
    .spacing(20.0)
    .into()
}
