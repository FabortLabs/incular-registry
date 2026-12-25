use crate::ui::kokonutui::model_selector::{Choice, Effort, Model, ModelSelector};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            Signal::new(Choice {
                model: 0,
                effort: 2,
            })
        },
        |choice, _| {
            let low = Effort::new("Low", "Answers right away.");
            let medium = Effort::new("Medium", "Thinks briefly first.");
            let high = Effort::new("High", "Thinks longer about hard problems.");
            let models = [
                Model::new(
                    "Large",
                    "The most capable, for hard work",
                    [low.clone(), medium.clone(), high],
                )
                .usual(1),
                Model::new("Middle", "Fast, for every day", [low.clone(), medium]),
                Model::new("Small", "The fastest, for short answers", [low]),
            ];
            let selector = ModelSelector::new(models, choice.clone());
            SizedBox::new().width(340.0).child(selector).into()
        },
    )
}
