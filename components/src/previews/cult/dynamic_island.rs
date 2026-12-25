use crate::ui::{
    button::{Button, ButtonVariant},
    cult::dynamic_island::{DynamicIsland, IslandSize},
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let ringing = Signal::new(false);
    Builder::new(move |_| {
        let island = if ringing.get() {
            DynamicIsland::new(
                "Call from Ada",
                IslandSize::Long,
                Text::new("Ada is calling"),
            )
        } else {
            DynamicIsland::new("Timer", IslandSize::Compact, Text::new("Timer 4:59"))
        };
        let toggle = ringing.clone();
        let button = Button::new("Change")
            .variant(ButtonVariant::Outline)
            .on_press(move || {
                toggle.set(!toggle.get_untracked());
            });
        Column::new([Widget::from(island), button.into()])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
    })
    .into()
}

/// Sizes
///
/// Between two of them it morphs.
pub fn sizes() -> Widget {
    let sizes = [
        ("Compact", IslandSize::Compact),
        ("Medium", IslandSize::Medium),
        ("Long", IslandSize::Long),
    ];
    Column::new(sizes.map(|(name, size)| DynamicIsland::new(name, size, Text::new(name))))
        .main_axis_size(MainAxisSize::Min)
        .spacing(16.0)
        .into()
}
