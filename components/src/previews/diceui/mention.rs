use crate::ui::diceui::mention::Mention;
use incular::prelude::*;

/// Type `@` and a letter.
pub fn preview() -> Widget {
    let people = [
        "Ada Lovelace",
        "Alan Turing",
        "Grace Hopper",
        "Linus Torvalds",
    ];
    let field = Mention::new("Comment", TextEditingController::new(), people)
        .placeholder("Type @ to mention someone")
        .lines(3, 6);
    SizedBox::new().width(320.0).child(field).into()
}

/// Another sign
pub fn channels() -> Widget {
    let channels = ["general", "design", "releases", "random"];
    let field = Mention::new("Message", TextEditingController::new(), channels)
        .placeholder("Type # for a channel")
        .sign('#');
    SizedBox::new().width(320.0).child(field).into()
}
