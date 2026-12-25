use crate::ui::ncdai::pull_quote::PullQuote;
use incular::prelude::*;

pub fn preview() -> Widget {
    let quote = PullQuote::new(
        "It took an afternoon to replace what we had been patching for two years.",
        "Ines Duarte",
        "Runs a small print shop",
    );
    SizedBox::new().width(380.0).child(quote).into()
}
