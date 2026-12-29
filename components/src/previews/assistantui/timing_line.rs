use crate::ui::assistantui::timing_line::TimingLine;
use incular::prelude::*;

pub fn preview() -> Widget {
    TimingLine::new()
        .part("First word", "0.4 s")
        .part("Speed", "86 tokens a second")
        .part("Tokens", "1,204")
        .part("Cost", "$0.02")
        .into()
}
