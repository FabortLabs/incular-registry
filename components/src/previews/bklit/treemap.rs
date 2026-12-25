use crate::ui::bklit::treemap::Treemap;
use incular::prelude::*;

pub fn preview() -> Widget {
    let folders = [
        ("Photos", 84.0),
        ("Videos", 61.0),
        ("Projects", 38.0),
        ("Music", 24.0),
        ("Documents", 17.0),
        ("Backups", 9.0),
        ("Other", 4.0),
    ];
    Treemap::new("Space in gigabytes", folders).into()
}
