//! A pulsing placeholder in the shape of content that is still loading.

use super::theme::Theme;
use incular::{
    prelude::*,
    widgets::{RepeatMode, RepeatingAnimationBuilder},
};
use std::time::Duration;

/// A block to put where content will be. It holds still when the user asks
/// for less motion.
#[derive(Clone, Copy, Debug)]
pub struct Skeleton {
    width: Option<f32>,
    height: f32,
    radius: Option<f32>,
}

impl Skeleton {
    /// A block that fills the width it is given.
    #[must_use]
    pub const fn new(height: f32) -> Self {
        Self {
            width: None,
            height,
            radius: None,
        }
    }

    /// A round block, for an avatar.
    #[must_use]
    pub const fn circle(size: f32) -> Self {
        Self {
            width: Some(size),
            height: size,
            radius: Some(size / 2.0),
        }
    }

    #[must_use]
    pub const fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
}

impl From<Skeleton> for Widget {
    fn from(value: Skeleton) -> Self {
        const FADE: Duration = Duration::from_millis(1000);
        Builder::new(move |context| {
            let theme = Theme::of(context);
            let radius = value.radius.unwrap_or(theme.radius - 2.0);
            let mut block = Container::new().height(value.height).decoration(
                BoxDecoration::new()
                    .color(theme.border)
                    .border_radius(BorderRadius::circular(radius)),
            );
            if let Some(width) = value.width {
                block = block.width(width);
            }
            RepeatingAnimationBuilder::new(
                |t: f32| 0.5f32.mul_add(-t, 1.0),
                FADE,
                move |_, opacity, _| Opacity::new(opacity, block.clone()),
            )
            .curve(Curve::EaseInOut)
            .repeat_mode(RepeatMode::Reverse)
            .paused(MediaQuery::maybe_reduce_motion_of(context).unwrap_or(false))
            .into()
        })
        .into()
    }
}
