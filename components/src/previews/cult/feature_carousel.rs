use crate::ui::{
    cult::feature_carousel::{Feature, FeatureCarousel},
    icons::lucide,
    theme::Theme,
    vector::vector,
};
use incular::prelude::*;

/// It goes on by itself until you point at it.
pub fn preview() -> Widget {
    let features = [
        ("Write", "Pages that link to each other", lucide::BOOK_OPEN),
        ("Plan", "Dates that everyone sees", lucide::CALENDAR),
        ("Ship", "One button, and it is out", lucide::ROCKET),
    ];
    let features = features.map(|(title, text, icon)| {
        let picture = Builder::new(move |context| vector(icon, 96.0, Theme::of(context).primary));
        Feature::new(title, text, picture)
    });
    FeatureCarousel::new("What it does", features).into()
}
