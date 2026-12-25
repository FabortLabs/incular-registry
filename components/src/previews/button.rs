use crate::ui::{
    button::{Button, ButtonSize, ButtonVariant},
    icon::{Glyph, icon},
    spinner::Spinner,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let presses = Signal::new(0_u32);
    Builder::new(move |_| {
        let pressed = presses.clone();
        Button::new(format!("Pressed {} times", presses.get()))
            .on_press(move || pressed.update(|count| *count += 1))
            .into()
    })
    .into()
}

/// Secondary
///
/// For the actions beside the main one.
pub fn secondary() -> Widget {
    Button::new("Secondary")
        .variant(ButtonVariant::Secondary)
        .into()
}

/// Outline
pub fn outline() -> Widget {
    Button::new("Outline")
        .variant(ButtonVariant::Outline)
        .into()
}

/// Ghost
///
/// No box until the pointer is on it, for toolbars and lists.
pub fn ghost() -> Widget {
    Button::new("Ghost").variant(ButtonVariant::Ghost).into()
}

/// Destructive
///
/// For actions that delete or cannot be undone.
pub fn destructive() -> Widget {
    Button::new("Delete")
        .variant(ButtonVariant::Destructive)
        .into()
}

/// Link
pub fn link() -> Widget {
    Button::new("Read more").variant(ButtonVariant::Link).into()
}

/// Sizes
pub fn sizes() -> Widget {
    Row::new([
        Button::new("Small").size(ButtonSize::Small),
        Button::new("Medium"),
        Button::new("Large").size(ButtonSize::Large),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}

/// Icon
///
/// Only an icon. The label is still what screen readers say.
pub fn icon_only() -> Widget {
    Button::icon("Close", |color| icon(Glyph::Close, 16.0, color))
        .variant(ButtonVariant::Outline)
        .into()
}

/// With an icon
///
/// `leading` puts it before the label and `trailing` after it.
pub fn with_icon() -> Widget {
    Row::new([
        Button::new("New project").leading(|color| icon(Glyph::Plus, 16.0, color)),
        Button::new("Next")
            .variant(ButtonVariant::Outline)
            .trailing(|color| icon(Glyph::ChevronRight, 16.0, color)),
    ])
    .main_axis_size(MainAxisSize::Min)
    .spacing(12.0)
    .into()
}

/// Loading
///
/// A spinner in place of the icon, while the button is off.
pub fn loading() -> Widget {
    Button::new("Saving")
        .leading(|color| Spinner::new("Saving").size(16.0).color(color).into())
        .enabled(false)
        .into()
}

/// Disabled
pub fn disabled() -> Widget {
    Button::new("Not yet").enabled(false).into()
}
