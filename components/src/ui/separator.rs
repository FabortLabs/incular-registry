//! A thin line between content.

use super::theme::Theme;
use incular::prelude::*;

#[derive(Clone, Copy, Debug)]
pub struct Separator {
    axis: Axis,
}

impl Separator {
    /// A line across the available width.
    #[must_use]
    pub const fn horizontal() -> Self {
        Self {
            axis: Axis::Horizontal,
        }
    }

    /// A line down the available height, so its parent must bound that.
    #[must_use]
    pub const fn vertical() -> Self {
        Self {
            axis: Axis::Vertical,
        }
    }
}

impl From<Separator> for Widget {
    fn from(value: Separator) -> Self {
        Builder::new(move |context| {
            let line = Container::new().color(Theme::of(context).border);
            match value.axis {
                Axis::Horizontal => line.height(1.0),
                Axis::Vertical => line.width(1.0),
            }
            .into()
        })
        .into()
    }
}
