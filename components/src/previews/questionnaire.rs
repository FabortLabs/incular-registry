use crate::ui::questionnaire::{Choice, Question, Questionnaire};
use incular::prelude::*;

pub fn preview() -> Widget {
    Questionnaire::new(
        "About your trip",
        [
            Question::one(
                "How do you want to travel?",
                [
                    Choice::new("Train").description("Slower, with a view"),
                    Choice::new("Plane").description("Two hours, door to door six"),
                    Choice::new("Car"),
                ],
            )
            .other("Something else"),
            Question::several(
                "What should we book?",
                [
                    Choice::new("A place to stay"),
                    Choice::new("Tickets for the museum"),
                    Choice::new("A table for dinner"),
                ],
            )
            .description("Choose as many as you like.")
            .optional(),
            Question::text("What should we know?", "Allergies, dates, wishes"),
        ],
    )
    .submit("Plan it")
    .into()
}

/// Several answers
pub fn several() -> Widget {
    Questionnaire::new(
        "Topics",
        [Question::several(
            "Which topics interest you?",
            ["Design", "Engineering", "Research"].map(Choice::new),
        )],
    )
    .submit("Save")
    .into()
}

/// In one's own words
pub fn text() -> Widget {
    Questionnaire::new(
        "Feedback",
        [
            Question::text("What could be better?", "Tell us in a sentence")
                .description("We read every answer."),
        ],
    )
    .submit("Send")
    .into()
}
