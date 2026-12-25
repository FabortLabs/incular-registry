use crate::ui::toolui::{
    choices::Answer,
    question_flow::{Question, QuestionFlow},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let questions = [
        Question::new(
            "What are you making?",
            [
                Answer::new("An app").description("For computers or phones"),
                Answer::new("A website"),
                Answer::new("Something else"),
            ],
        )
        .description("This sets up the right template."),
        Question::new(
            "Who works on it?",
            [Answer::new("Only me"), Answer::new("A team")],
        ),
    ];
    let flow = QuestionFlow::new("Your project", questions).on_finish(|_answers| {});
    SizedBox::new().width(400.0).child(flow).into()
}
