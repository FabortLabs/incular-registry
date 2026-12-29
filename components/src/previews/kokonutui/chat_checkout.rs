use crate::ui::{
    countdown::pause,
    drawing::{drawing, stroke},
    kokonutui::chat_checkout::{ChatCheckout, CheckoutItem, Payment},
    theme::hex,
};
use incular::prelude::*;
use std::time::Duration;

/// A bag of coffee.
fn bag() -> Widget {
    drawing(Size::new(34.0, 42.0), (), |(), canvas, _| {
        let block = |canvas: &mut Canvas, x, y, width, height, color| {
            let area = Rect::from_origin_size(Offset::new(x, y), Size::new(width, height));
            canvas.draw_rect(area, &Paint::new().color(hex(color)));
        };
        block(canvas, 4.0, 8.0, 26.0, 33.0, 0x00c0_9166);
        block(canvas, 4.0, 8.0, 26.0, 2.5, 0x00a8_7a50);
        block(canvas, 3.0, 2.0, 28.0, 6.0, 0x008a_6240);
        block(canvas, 8.0, 19.0, 18.0, 16.0, 0x00f6_efe6);
        block(canvas, 12.0, 30.0, 10.0, 1.2, 0x006f_4e37);
        canvas.draw_circle(
            Offset::new(17.0, 24.5),
            2.8,
            &Paint::new().color(hex(0x006f_4e37)),
        );
        let split = stroke(hex(0x00f6_efe6), 0.8);
        canvas.draw_line(Offset::new(18.0, 22.2), Offset::new(16.0, 26.8), &split);
    })
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(2), Signal::new(Payment::Open(None))),
        |(count, payment), _| {
            let coffee = CheckoutItem::new("Ethiopia Guji", "Whole bean, 250 g", 1900)
                .most(6)
                .picture(bag());
            let order = ChatCheckout::new(
                "Northside Roasters",
                coffee,
                count.clone(),
                payment.clone(),
                |_| {},
            )
            .tax(800)
            .card("Visa •••• 4242")
            .delivery("Arrives in 2 days");
            let mut layers: Vec<Widget> = vec![order.into()];
            if payment.get() == Payment::Running {
                // The bank of a real app, as time that goes by.
                let payment = payment.clone();
                let time = Duration::from_millis(1500);
                let work = pause(time, SizedBox::shrink(), move || {
                    payment.set(Payment::Paid("7F2K".to_owned()));
                });
                layers.push(Positioned::new(work).left(0.0).top(0.0).into());
            }
            SizedBox::new()
                .width(420.0)
                .child(Stack::new(layers))
                .into()
        },
    )
}
