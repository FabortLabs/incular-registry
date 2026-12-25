use crate::ui::kokonutui::patch_cable::PatchCable;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new([(0, 1), (2, 0)].into()),
        |cables, _| {
            PatchCable::new(
                ["Microphone", "Keyboard", "Guitar", "Drums"],
                ["Speakers", "Recorder", "Headphones", "Stream"],
                cables.clone(),
            )
            .into()
        },
    )
}
