use crate::ui::cult::suggestion_card::{Suggestion, SuggestionCard};
use incular::prelude::*;

pub fn preview() -> Widget {
    let suggestions = [
        Suggestion::new("Patcher", 24, 0),
        Suggestion::new("Reviewer", 22, 2),
    ];
    let commits = Signal::new(0_u32);
    let add = commits.clone();
    Builder::new(move |_| {
        let (count, add) = (commits.get(), add.clone());
        let card = SuggestionCard::new(
            "Retry failed uploads",
            "Open",
            suggestions.clone(),
            move || {
                add.set(count + 1);
            },
        );
        match count {
            0 => card.into(),
            _ => card.commit("Committed").into(),
        }
    })
    .into()
}
