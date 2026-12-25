use crate::ui::{
    button::{Button, ButtonVariant},
    checkbox::Checkbox,
    diceui::action_bar::ActionBar,
};
use incular::prelude::*;
use std::collections::BTreeSet;

/// Check some of them to bring out the bar.
pub fn preview() -> Widget {
    let files = Signal::new(vec!["Budget", "Holiday plans", "Letter to Ada", "Recipes"]);
    let checked = Signal::new(BTreeSet::from([1, 2]));
    let count = Signal::new(2);
    let (list, chosen, number) = (files.clone(), checked.clone(), count.clone());
    let rows = Builder::new(move |_| {
        let now = chosen.get();
        let rows = list.get().into_iter().enumerate().map(|(index, name)| {
            let (chosen, number) = (chosen.clone(), number.clone());
            Checkbox::new(name, Signal::new(now.contains(&index))).on_change(move |on| {
                chosen.update(|chosen| {
                    if on {
                        chosen.insert(index);
                    } else {
                        chosen.remove(&index);
                    }
                });
                number.set(chosen.get_untracked().len());
            })
        });
        Column::new(rows)
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(12.0)
            .into()
    });
    let clear = {
        let (checked, count) = (checked.clone(), count.clone());
        move || {
            checked.set(BTreeSet::new());
            count.set(0);
        }
    };
    let (remove, done) = (checked, clear.clone());
    let actions = [
        Button::new("Share").variant(ButtonVariant::Outline),
        Button::new("Delete")
            .variant(ButtonVariant::Destructive)
            .on_press(move || {
                let gone = remove.get_untracked();
                files.update(|files| {
                    let mut index = 0;
                    files.retain(|_| {
                        index += 1;
                        !gone.contains(&(index - 1))
                    });
                });
                done();
            }),
    ];
    SizedBox::new()
        .width(340.0)
        .height(230.0)
        .child(ActionBar::new(rows, count, actions).on_clear(clear))
        .into()
}
