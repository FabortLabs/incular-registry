//! Something that moves when it appears, with a button to see it again.

use super::{
    button::{Button, ButtonSize, ButtonVariant},
    marks::{Mark, mark},
};
use incular::{
    prelude::*,
    widgets::{KeyedSubtree, ValueKey},
};
use std::rc::Rc;

/// As large as its parent. Where that has no height, such as in a page that
/// scrolls, it is as high as what it shows.
#[derive(Clone)]
pub struct Replay {
    build: Rc<dyn Fn() -> Widget>,
}

impl Replay {
    /// `build` is called again each time, so that everything in it starts
    /// anew.
    #[must_use]
    pub fn new<W: Into<Widget>>(build: impl Fn() -> W + 'static) -> Self {
        Self {
            build: Rc::new(move || build().into()),
        }
    }
}

impl From<Replay> for Widget {
    fn from(value: Replay) -> Self {
        Self::with_mounted_value(
            || Signal::new(0_u64),
            move |times, _| {
                let again = times.clone();
                let button = Button::icon("Play again", |color| mark(Mark::Retry, 14.0, color))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Small)
                    .on_press(move || again.update(|times| *times += 1));
                let shown = KeyedSubtree::new(ValueKey::new(times.get()), (value.build)());
                let (shown, button) = (Self::from(shown), Self::from(button));
                LayoutBuilder::new(move |_, room| {
                    let (shown, size) = if room.max_height().is_finite() {
                        (Expanded::new(shown.clone()).into(), MainAxisSize::Max)
                    } else {
                        (shown.clone(), MainAxisSize::Min)
                    };
                    Column::new([shown, button.clone()])
                        .main_axis_size(size)
                        .spacing(8.0)
                        .into()
                })
                .into()
            },
        )
    }
}
