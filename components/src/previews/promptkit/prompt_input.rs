use crate::ui::{
    button::{Button, ButtonVariant},
    marks::{Mark, mark},
    promptkit::prompt_input::PromptInput,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let text = TextEditingController::with_text("Plan a weekend by the sea");
    let attach = Button::icon("Attach a file", |color| mark(Mark::Paperclip, 18.0, color))
        .variant(ButtonVariant::Ghost);
    let input = PromptInput::new("Message", text, |_prompt| {})
        .placeholder("Ask anything")
        .actions([attach]);
    SizedBox::new().width(400.0).child(input).into()
}
