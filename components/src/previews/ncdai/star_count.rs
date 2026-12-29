use crate::ui::ncdai::star_count::StarCount;
use incular::prelude::*;

pub fn preview() -> Widget {
    // Open the page of the repository here.
    StarCount::new("FabortLabs/incular", 12_480, || {}).into()
}
