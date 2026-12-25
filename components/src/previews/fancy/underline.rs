use crate::ui::fancy::underline::{Underline, UnderlineMotion};
use incular::prelude::*;

pub fn preview() -> Widget {
    Wrap::new([
        Underline::new("From the middle", || {}),
        Underline::new("In and out", || {}).motion(UnderlineMotion::ComesInGoesOut),
        Underline::new("Out and in", || {}).motion(UnderlineMotion::GoesOutComesIn),
        Underline::new("Filling up", || {}).motion(UnderlineMotion::ToBackground),
    ])
    .spacing(32.0)
    .run_spacing(24.0)
    .into()
}
