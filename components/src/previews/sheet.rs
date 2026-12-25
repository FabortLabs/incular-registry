use crate::ui::{
    badge::Badge,
    button::{Button, ButtonVariant},
    input::Input,
    sheet::{Sheet, SheetSide},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let open = Signal::new(false);
    let (show, save) = (open.clone(), open.clone());
    let name = TextEditingController::with_text("Ada Lovelace");
    let sheet = Sheet::new("Edit profile", open, move |_| {
        Input::new("Name", name.clone()).into()
    })
    .description("Others see this name.")
    .extent(300.0)
    .actions(move || {
        let save = save.clone();
        vec![
            Button::new("Save")
                .on_press(move || {
                    save.set(false);
                })
                .into(),
        ]
    });
    Row::new([
        Widget::from(
            Button::new("Edit profile")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    show.set(true);
                }),
        ),
        sheet.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
    .into()
}

/// Sides
///
/// From any edge of the window.
pub fn sides() -> Widget {
    let sheet =
        |label: &str, side| {
            let open = Signal::new(false);
            let show = open.clone();
            let sheet = Sheet::new(label, open, |_| Badge::new("From this side").into())
                .side(side)
                .extent(180.0);
            Row::new([
                Widget::from(Button::new(label).variant(ButtonVariant::Outline).on_press(
                    move || {
                        show.set(true);
                    },
                )),
                sheet.into(),
            ])
            .main_axis_size(MainAxisSize::Min)
        };
    Wrap::new([
        sheet("Start", SheetSide::Start),
        sheet("End", SheetSide::End),
        sheet("Top", SheetSide::Top),
        sheet("Bottom", SheetSide::Bottom),
    ])
    .spacing(12.0)
    .run_spacing(12.0)
    .into()
}
