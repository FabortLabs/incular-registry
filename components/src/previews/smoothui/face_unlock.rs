use crate::ui::{
    button::{Button, ButtonVariant},
    smoothui::face_unlock::{FaceUnlock, Lock},
    theme::Theme,
    timer,
};
use incular::prelude::*;
use std::time::Duration;

fn unlock(first: Lock) -> Widget {
    Widget::with_mounted_value(
        move || (Signal::new(first), Signal::new(false)),
        |(lock, looking), context| {
            let theme = Theme::of(context);
            let line = |text: &str, style| Text::new(text.to_owned()).style(style);
            let codes = Column::new([
                line("Recovery codes", Theme::label(theme.foreground)),
                line("4F7K-22MD   9QXA-71LC", Theme::text(theme.muted_foreground)),
                line("B0RT-58WE   K3ZN-06HU", Theme::text(theme.muted_foreground)),
            ])
            .main_axis_alignment(MainAxisAlignment::Center)
            .spacing(8.0);
            let codes = Container::new()
                .width(300.0)
                .height(150.0)
                .color(theme.muted)
                .child(codes);
            let look = looking.clone();
            let private = FaceUnlock::new("Show the recovery codes", codes, lock.clone(), {
                move || {
                    look.set(true);
                }
            });
            let shut = lock.clone();
            let again = Button::new("Lock")
                .variant(ButtonVariant::Outline)
                .enabled(lock.get() == Lock::Open)
                .on_press(move || {
                    shut.set(Lock::Locked);
                });
            let all = Column::new([Widget::from(private), again.into()])
                .main_axis_size(MainAxisSize::Min)
                .spacing(14.0);
            // The camera's answer takes a while.
            let (open, stop) = (lock.clone(), looking.clone());
            let wait = Duration::from_millis(2000);
            timer::every(
                wait,
                looking.clone(),
                move || {
                    stop.set(false);
                    open.set(Lock::Open);
                },
                all,
            )
        },
    )
}

pub fn preview() -> Widget {
    unlock(Lock::Locked)
}

/// A face that is not known
///
/// The next press tries again.
pub fn failed() -> Widget {
    unlock(Lock::Failed)
}
