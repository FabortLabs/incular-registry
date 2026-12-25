use crate::ui::neobrutalism::progress::Progress;
use incular::prelude::*;

pub fn preview() -> Widget {
    Progress::new("Upload", 0.62).into()
}
