use crate::ui::kokonutui::token_alternatives::{Token, TokenAlternatives};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Vec::new()),
        |picked, _| {
            let tokens = [
                Token::text("The lighthouse was built in"),
                Token::choice([("1867", 46), ("1876", 31), ("1857", 23)]),
                Token::text("by a"),
                Token::choice([("local", 71), ("Scottish", 22), ("naval", 7)]),
                Token::text("engineer, and its lamp can be seen for"),
                Token::choice([("twenty", 58), ("eighteen", 42)]),
                Token::text("miles."),
            ];
            let answer = TokenAlternatives::new(tokens, picked.clone(), |_, _| {});
            SizedBox::new().width(380.0).child(answer).into()
        },
    )
}
