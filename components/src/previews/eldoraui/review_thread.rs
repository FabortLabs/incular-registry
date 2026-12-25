use crate::ui::eldoraui::review_thread::{Comment, ReviewThread};
use incular::prelude::*;

pub fn preview() -> Widget {
    let comments = Signal::new(vec![
        Comment::new("Ada", "2 hours ago", "What happens for an empty list?"),
        Comment::new("Grace", "1 hour ago", "It returns early, see line 12."),
    ]);
    let replies = comments.clone();
    ReviewThread::new(
        "let first = items.first()?;",
        comments,
        Signal::new(false),
        move |text| {
            replies.update(|comments| comments.push(Comment::new("You", "now", text)));
        },
    )
    .into()
}
