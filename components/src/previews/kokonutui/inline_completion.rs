use crate::ui::{
    kokonutui::inline_completion::{Completion, InlineCompletion},
    theme::Theme,
};
use incular::prelude::*;

/// What this one knows how to write. An app would ask a model.
const LETTER: [&str; 5] = [
    "Hi Maya,\n\n",
    "Thanks for the update on the launch timeline. ",
    "Thursday works for me, so let's move the review to 3pm. ",
    "I'll share the updated deck with the team before then. ",
    "Let me know if anything changes on your side.",
];

/// The rest of the sentence that `text` is in.
fn rest_of(text: &str) -> Option<String> {
    let letter = LETTER.concat();
    let written = letter.starts_with(text).then_some(text.len())?;
    let mut end = 0;
    for sentence in LETTER {
        end += sentence.len();
        if end > written {
            return Some(letter[written..end].to_owned());
        }
    }
    None
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let start = "Hi Maya,\n\nThanks for the update on the ";
            let completion = Completion::offering(rest_of(start).unwrap_or_default());
            (TextEditingController::with_text(start), completion)
        },
        |(text, completion), context| {
            let theme = Theme::of(context);
            let answer = completion.clone();
            let field = InlineCompletion::new(
                "Reply to Maya",
                text.clone(),
                completion.clone(),
                move |text| answer.offer(rest_of(&text).unwrap_or_default()),
            )
            .placeholder("Start with “Hi Maya,”");
            Container::new()
                .width(420.0)
                .decoration(
                    BoxDecoration::new()
                        .color(theme.card)
                        .border(Border::new(1.0, theme.border))
                        .border_radius(BorderRadius::circular(theme.radius * 1.5)),
                )
                .child(field)
                .into()
        },
    )
}
