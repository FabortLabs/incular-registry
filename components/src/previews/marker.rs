use crate::ui::{
    icons::lucide,
    marker::{Marker, MarkerVariant},
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Marker::new("Read 4 files and ran the tests")
        .icon(|color| vector(lucide::SEARCH, 16.0, color))
        .into()
}

/// Separator
///
/// Divides what is above from what is below.
pub fn separator() -> Widget {
    Marker::new("Today")
        .variant(MarkerVariant::Separator)
        .into()
}

/// Border
pub fn border() -> Widget {
    Marker::new("Ada joined the conversation")
        .icon(|color| vector(lucide::USER_PLUS, 16.0, color))
        .variant(MarkerVariant::Border)
        .into()
}

/// Busy
///
/// For something that goes on now.
pub fn busy() -> Widget {
    Marker::new("Looking through the archive").busy(true).into()
}

/// Pressable
pub fn pressable() -> Widget {
    Marker::new("Switched to the branch fix-login")
        .icon(|color| vector(lucide::GIT_BRANCH, 16.0, color))
        .on_press(|| {})
        .into()
}
