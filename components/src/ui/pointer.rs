//! Widgets that follow the pointer.

use incular::prelude::*;

/// Rebuilds a widget with the place of the pointer over it, or `None` while
/// the pointer is elsewhere.
#[must_use]
pub fn following(build: impl Fn(Option<Offset>) -> Widget + 'static) -> Widget {
    Widget::with_mounted_value(
        || Signal::new(None),
        move |at, _| {
            let (enter, moved, exit) = (at.clone(), at.clone(), at.clone());
            MouseRegion::new(build(at.get()))
                .on_enter(move |event| {
                    enter.set(Some(event.local_position));
                })
                .on_hover(move |event| {
                    moved.set(Some(event.local_position));
                })
                .on_exit(move |_| {
                    exit.set(None);
                })
                .into()
        },
    )
}
