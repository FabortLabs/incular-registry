use crate::ui::{sortable::Sortable, theme::Theme};
use incular::prelude::*;

pub fn preview() -> Widget {
    let tasks = ["Write the outline", "Draw the figures", "Ask for a review"];
    let tasks = Signal::new(tasks.map(String::from).to_vec());
    let list = Sortable::new("Tasks", tasks, String::clone, |task| {
        let task = task.clone();
        Builder::new(move |context| {
            let color = Theme::of(context).foreground;
            Text::new(task.clone()).style(Theme::text(color)).into()
        })
        .into()
    });
    SizedBox::new().width(320.0).child(list).into()
}
