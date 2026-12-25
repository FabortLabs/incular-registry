use crate::ui::kokonutui::context_meter::{ContextMeter, ContextSegment};
use incular::prelude::*;

pub fn preview() -> Widget {
    let segments = [
        ContextSegment::new("System prompt", 3_100),
        ContextSegment::new("Tools", 14_200),
        ContextSegment::new("Files", 38_600),
        ContextSegment::new("Messages", 61_000),
    ];
    let meter = ContextMeter::new(200_000, segments)
        .compact_at(0.8)
        .on_compact(|| {});
    SizedBox::new().width(360.0).child(meter).into()
}
