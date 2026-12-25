use crate::ui::promptkit::prompt_suggestion::PromptSuggestion;
use incular::prelude::*;

pub fn preview() -> Widget {
    let start = ["Tell me a joke", "What is new?"]
        .map(|text| PromptSuggestion::new(text, |_prompt| {}));
    let complete = [
        "Plan a trip to the coast",
        "Plan a dinner for six",
        "Make a meal plan",
    ]
    .map(|text| PromptSuggestion::new(text, |_prompt| {}).completing("plan"));
    let list = Column::new(complete)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch);
    let pills = Wrap::new(start).spacing(8.0).run_spacing(8.0);
    SizedBox::new()
        .width(340.0)
        .child(
            Column::new([Widget::from(pills), list.into()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(20.0),
        )
        .into()
}
