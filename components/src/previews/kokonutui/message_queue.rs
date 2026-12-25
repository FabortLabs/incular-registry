use crate::ui::kokonutui::message_queue::MessageQueue;
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let waiting = ["Use the new icons too", "Then write a changelog"];
            let waiting = (0..).zip(waiting.map(str::to_owned));
            (Signal::new(waiting.collect()), Signal::new(true))
        },
        |(waiting, busy), _| {
            let stop = busy.clone();
            let queue = MessageQueue::new(waiting.clone(), busy.get(), move || {
                stop.set(false);
            });
            SizedBox::new().width(400.0).child(queue).into()
        },
    )
}
