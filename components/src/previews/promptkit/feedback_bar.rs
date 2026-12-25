use crate::ui::promptkit::feedback_bar::FeedbackBar;
use incular::prelude::*;

pub fn preview() -> Widget {
    let shown = Signal::new(true);
    Builder::new(move |_| {
        if !shown.get() {
            return Text::new("Thank you!").into();
        }
        let answered = shown.clone();
        FeedbackBar::new("Was this answer helpful?", move |_feedback| {
            answered.set(false);
        })
        .into()
    })
    .into()
}
