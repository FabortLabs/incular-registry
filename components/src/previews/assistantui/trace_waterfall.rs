use crate::ui::assistantui::trace_waterfall::{Outcome, Span, TraceWaterfall};
use incular::prelude::*;

pub fn preview() -> Widget {
    TraceWaterfall::new([
        Span::new("Answer", 0, 0.0, 6400.0),
        Span::new("Think", 1, 0.0, 1300.0)
            .fact("Tokens", "412")
            .fact("Model", "Large"),
        Span::new("Search the tides", 1, 1300.0, 1900.0).fact("Results", "8"),
        Span::new("Read a table", 2, 1700.0, 900.0),
        Span::new("Fetch the map", 1, 1500.0, 640.0)
            .outcome(Outcome::Failed)
            .fact("Error", "Timed out"),
        Span::new("Write", 1, 3300.0, 3100.0).outcome(Outcome::Running),
    ])
    .into()
}
