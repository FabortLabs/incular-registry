use crate::ui::{
    cult::wizard::{Wizard, WizardStep},
    input::Input,
    radio_group::{Radio, RadioGroup},
    switch::Switch,
    theme::Theme,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let name = Signal::new(String::new());
    let write = name.clone();
    let text = TextEditingController::new();
    let region = Signal::new(Some("Oslo"));
    let backups = Signal::new(true);
    let steps = [
        WizardStep::new("Name", move || {
            let write = write.clone();
            Input::new("Name of the project", text.clone())
                .placeholder("atlas")
                .on_change(move |text| {
                    write.set(text);
                })
                .into()
        })
        .ready(move || !name.get().trim().is_empty()),
        WizardStep::new("Region", move || {
            let regions = ["Oslo", "Dublin", "Osaka"];
            let regions = regions.map(|region| Radio::new(region, region));
            RadioGroup::new("Region", region.clone(), regions).into()
        }),
        WizardStep::new("Backups", move || {
            Switch::new("Back up every night", backups.clone()).into()
        }),
    ];
    let made = Signal::new(false);
    let done = made.clone();
    let wizard =
        Wizard::new("New project", Signal::new(0), Signal::new(true), steps).on_done(move || {
            done.set(true);
        });
    let told = Builder::new(move |context| {
        let told = if made.get() {
            "Your project is ready."
        } else {
            "Press a step to open or close it."
        };
        let style = Theme::small(Theme::of(context).muted_foreground);
        Text::new(told).style(style).into()
    });
    Column::new([Widget::from(wizard), told.into()])
        .main_axis_size(MainAxisSize::Min)
        .spacing(12.0)
        .into()
}
