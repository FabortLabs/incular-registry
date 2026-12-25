use crate::ui::{
    astryx::log_stream::{LogEntry, LogLevel, LogStream},
    button::{Button, ButtonSize, ButtonVariant},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let entries = Signal::new(vec![
        LogEntry::new("14:02:11", LogLevel::Info, "Listening on port 8080").source("api"),
        LogEntry::new("14:02:12", LogLevel::Debug, "Opened 4 connections").source("db"),
        LogEntry::new("14:02:15", LogLevel::Info, "GET /orders 200 in 18 ms").source("api"),
        LogEntry::new("14:02:19", LogLevel::Warning, "Query took 1.2 s").source("db"),
        LogEntry::new("14:02:21", LogLevel::Error, "POST /orders 500").source("api"),
        LogEntry::new("14:02:22", LogLevel::Info, "Trying again in 2 s").source("api"),
        LogEntry::new("14:02:24", LogLevel::Info, "POST /orders 201 in 40 ms").source("api"),
    ]);
    let log = LogStream::new("Server log", entries.clone()).height(160.0);
    let add = Button::new("Send a request")
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Small)
        .on_press(move || {
            let entry = LogEntry::new("14:02:30", LogLevel::Info, "GET /orders 200 in 9 ms");
            entries.update(|entries| entries.push(entry.source("api")));
        });
    SizedBox::new()
        .width(460.0)
        .child(
            Column::new([Widget::from(log), add.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(12.0),
        )
        .into()
}
