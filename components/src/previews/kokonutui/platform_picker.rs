use crate::ui::{
    kokonutui::platform_picker::{PickerStep, Platform, PlatformPicker},
    theme::hex,
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            (
                Signal::new(PickerStep::Picking),
                Signal::new(false),
                Signal::new([1, 0, 0, 2, 0, 0]),
            )
        },
        |(step, busy, accounts), _| {
            let [mail, calendar, notes, code, chat, files] = accounts.get();
            let platforms = [
                Platform::new("Mail", hex(0x00ef_4444)).connected(mail),
                Platform::new("Calendar", hex(0x003b_82f6))
                    .hint("Sign in with your handle and an app password.")
                    .connected(calendar),
                Platform::new("Notes", hex(0x00fa_cc15)).connected(notes),
                Platform::new("Forge", hex(0x0018_181b)).connected(code),
                Platform::new("Chat", hex(0x008b_5cf6))
                    .hint("Connect a channel with its address.")
                    .connected(chat),
                Platform::new("Files", hex(0x0010_b981)).connected(files),
            ];
            let start = busy.clone();
            let picker = PlatformPicker::new(platforms, step.clone(), move |_| {
                start.set(true);
            })
            .limit(6);
            // Stands in for the real connection.
            let (step, done, accounts) = (step.clone(), busy.clone(), accounts.clone());
            let connected = move || {
                if let PickerStep::Connecting(index) = step.get_untracked() {
                    accounts.update(|all| all[index] += 1);
                }
                done.set(false);
                step.set(PickerStep::Picking);
            };
            every(Duration::from_millis(1200), busy.clone(), connected, picker)
        },
    )
}
