//! A box that keeps its shape as its width changes.

use super::theme::Theme;
use incular::{prelude::*, widgets};

/// Sizes `child` to a width-to-height ratio and rounds its corners.
#[derive(Clone)]
pub struct AspectRatio {
    ratio: f32,
    child: Widget,
}

impl AspectRatio {
    /// `ratio` is width divided by height, such as `16.0 / 9.0`.
    #[must_use]
    pub fn new(ratio: f32, child: impl Into<Widget>) -> Self {
        Self {
            ratio,
            child: child.into(),
        }
    }
}

impl From<AspectRatio> for Widget {
    fn from(value: AspectRatio) -> Self {
        Builder::new(move |context| {
            let radius = BorderRadius::circular(Theme::of(context).radius);
            widgets::AspectRatio::new(value.ratio, ClipRRect::new(radius, value.child.clone()))
                .into()
        })
        .into()
    }
}
