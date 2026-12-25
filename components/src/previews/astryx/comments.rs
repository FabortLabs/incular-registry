use crate::ui::astryx::comments::{Comment, CommentAction, Comments, Entry};
use incular::prelude::*;

pub fn preview() -> Widget {
    let thread = |first, replies, resolved| Entry::Thread {
        first,
        replies,
        resolved,
    };
    let entries = Signal::new(vec![
        thread(
            Comment::new(
                "Ada Holt",
                "Monday",
                "The door is too narrow for the piano.",
            ),
            vec![Comment::new("Tom Reed", "Monday", "Made it 10 cm wider.")],
            true,
        ),
        Entry::Event {
            text: "Tom Reed added a new plan".into(),
            time: "Tuesday".into(),
        },
        thread(
            Comment::new("Ines Marsh", "2 hours ago", "Can the roof be slate?"),
            vec![Comment::new(
                "Ada Holt",
                "1 hour ago",
                "It can, for a bit more.",
            )],
            false,
        ),
    ]);
    let own = entries.clone();
    let act = move |action| {
        own.update(|entries| match action {
            CommentAction::Add(text) => entries.push(Entry::Thread {
                first: Comment::new("You", "now", text),
                replies: Vec::new(),
                resolved: false,
            }),
            CommentAction::Reply { thread, text } => {
                if let Some(Entry::Thread { replies, .. }) = entries.get_mut(thread) {
                    replies.push(Comment::new("You", "now", text));
                }
            }
            CommentAction::Resolve { thread, resolved } => {
                if let Some(Entry::Thread { resolved: is, .. }) = entries.get_mut(thread) {
                    *is = resolved;
                }
            }
        });
    };
    SizedBox::new()
        .width(420.0)
        .child(Comments::new(entries, act))
        .into()
}
