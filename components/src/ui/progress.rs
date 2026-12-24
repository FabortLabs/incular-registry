//! A bar showing how much of a task is done.

use super::theme::Theme;
use incular::prelude::*;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Progress {
    label: String,
    fraction: f32,
}

impl Progress {
    /// `fraction` is clamped to 0 to 1; NaN counts as 0. `label` names the
    /// task for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, fraction: f32) -> Self {
        Self {
            label: label.into(),
            fraction: if fraction.is_nan() {
                0.0
            } else {
                fraction.clamp(0.0, 1.0)
            },
        }
    }

    fn build(&self, theme: &Theme) -> Widget {
        const HEIGHT: f32 = 8.0;
        let rounded = |color: Color| {
            BoxDecoration::new()
                .color(color)
                .border_radius(BorderRadius::circular(HEIGHT / 2.0))
        };
        let fraction = self.fraction;
        let fill = rounded(theme.primary);
        let bar = LayoutBuilder::new(move |_, constraints| {
            Align::new(
                Alignment::CENTER_LEFT,
                AnimatedContainer::new(Duration::from_millis(200))
                    .width(constraints.max_width() * fraction)
                    .height(HEIGHT)
                    .decoration(fill.clone()),
            )
            .into()
        });
        let percent = f64::from((self.fraction * 100.0).round());
        Semantics::new(
            Container::new()
                .height(HEIGHT)
                .decoration(rounded(theme.muted))
                .child(bar),
        )
        .role(SemanticRole::ProgressBar)
        .label(self.label.clone())
        .value(format!("{percent}%"))
        .numeric_range(0.0, 100.0)
        .numeric_value(percent)
        .into()
    }
}

impl From<Progress> for Widget {
    fn from(value: Progress) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}
