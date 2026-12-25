use crate::ui::ncdai::wheel_picker::{WheelPicker, WheelPickerGroup};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(9), Signal::new(6)),
        |(hour, minute), _| {
            let hours = (0..24).map(|hour| format!("{hour:02}"));
            let minutes = (0..12).map(|step| format!("{:02}", step * 5));
            let wheels = WheelPickerGroup::new([
                WheelPicker::new("Hour", hours, hour.clone()),
                WheelPicker::new("Minute", minutes, minute.clone()),
            ]);
            SizedBox::new().width(200.0).child(wheels).into()
        },
    )
}
