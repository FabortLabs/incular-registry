use crate::ui::{
    kokonutui::currency_transfer::{Account, CurrencyTransfer},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(1_usize), Signal::new(true)),
        |(done, running), _| {
            let transfer = CurrencyTransfer::new(
                Account::new("Savings", "USD", 50_000),
                Account::new("Ines Prado", "EUR", 42_840),
                "0.8568",
            );
            let steps = ["Paid", "Exchanged", "Sent on", "Arrived"];
            let transfer = transfer.steps(steps, done.get());
            let transfer = SizedBox::new().width(380.0).child(transfer);
            let (next, stop) = (done.clone(), running.clone());
            let tick = move || {
                next.update(|done| *done += 1);
                if next.get_untracked() == steps.len() {
                    stop.set(false);
                }
            };
            every(Duration::from_secs(3), running.clone(), tick, transfer)
        },
    )
}
