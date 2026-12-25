use crate::ui::eightbit::progress::Progress;
use incular::prelude::*;

pub fn preview() -> Widget {
    Progress::new("Download", 0.65).into()
}
