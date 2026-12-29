use crate::ui::assistantui::quota_banner::QuotaBanner;
use incular::prelude::*;

pub fn preview() -> Widget {
    QuotaBanner::new("messages", 32, 50, "Resets in 3 hours").into()
}

/// Nearly used up
pub fn tight() -> Widget {
    QuotaBanner::new("messages", 47, 50, "Resets in 3 hours")
        .action("Get more", || {})
        .into()
}

/// Used up
pub fn empty() -> Widget {
    QuotaBanner::new("messages", 50, 50, "Resets in 20 minutes")
        .action("Get more", || {})
        .into()
}
