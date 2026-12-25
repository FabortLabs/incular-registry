use crate::ui::{
    button::{Button, ButtonVariant},
    card::Card,
    motionprimitives::transition_panel::TransitionPanel,
};
use incular::prelude::*;

const STEPS: [(&str, &str); 3] = [
    ("Pick a folder", "Everything in it is kept in step."),
    ("Name this computer", "Others see the name when you share."),
    ("All set", "Your files are on their way."),
];

pub fn preview() -> Widget {
    let active = Signal::new(0_usize);
    Builder::new(move |_| {
        let (back, next) = (active.clone(), active.clone());
        let panel = TransitionPanel::new(active.clone(), |index| {
            let (title, text) = STEPS[index];
            Card::new().title(title).description(text).into()
        });
        let buttons = Row::new([
            Button::new("Back")
                .variant(ButtonVariant::Outline)
                .enabled(active.get() > 0)
                .on_press(move || back.update(|step| *step -= 1)),
            Button::new("Next")
                .enabled(active.get() + 1 < STEPS.len())
                .on_press(move || next.update(|step| *step += 1)),
        ])
        .main_axis_alignment(MainAxisAlignment::SpaceBetween);
        SizedBox::new()
            .width(320.0)
            .child(
                Column::new([Widget::from(panel), buttons.into()])
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(12.0),
            )
            .into()
    })
    .into()
}
