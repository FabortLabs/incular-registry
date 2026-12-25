use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    kokonutui::order_status::OrderStatus,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(2_u8),
        |step, _| {
            let done = step.get();
            let next = step.clone();
            let status = OrderStatus::new(
                "Corner Café",
                "12 Mill Lane",
                f32::from(done) / 5.0,
                u16::from(5 - done) * 4,
            );
            let button = Button::new("Next update")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Small)
                .on_press(move || next.update(|step| *step = (*step + 1) % 6));
            let all = Column::new([Widget::from(status), button.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0);
            SizedBox::new().width(400.0).child(all).into()
        },
    )
}
