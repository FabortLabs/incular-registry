use crate::ui::fancy::underline::{Underline, UnderlineMotion};
use incular::prelude::*;

pub fn preview() -> Widget {
    Underline::new("From the middle", || {}).into()
}

/// In and out
///
/// It comes in from one side and leaves by the other.
pub fn in_and_out() -> Widget {
    Underline::new("In and out", || {})
        .motion(UnderlineMotion::ComesInGoesOut)
        .into()
}

/// Out and in
///
/// There at first. It leaves, and comes back.
pub fn out_and_in() -> Widget {
    Underline::new("Out and in", || {})
        .motion(UnderlineMotion::GoesOutComesIn)
        .into()
}

/// To background
///
/// The line grows until it is the background.
pub fn to_background() -> Widget {
    Underline::new("To background", || {})
        .motion(UnderlineMotion::ToBackground)
        .into()
}
