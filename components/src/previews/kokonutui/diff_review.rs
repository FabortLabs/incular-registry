use crate::ui::kokonutui::diff_review::{Decisions, DiffReview, FileEdit};
use incular::prelude::*;

fn files() -> [FileEdit; 3] {
    [
        FileEdit::created(
            "src/postcode.rs",
            "/// Whether `text` looks like one.\npub fn is_postcode(text: &str) -> bool {\n    (5..=8).contains(&text.trim().len())\n}",
        ),
        FileEdit::new(
            "src/checkout/form.rs",
            18,
            "fn check(form: &Form) -> Result {\n    if form.postcode.is_empty() {\n        return Err(\"Required\");\n    }\n    Ok(())",
            "fn check(form: &Form) -> Result {\n    if !is_postcode(&form.postcode) {\n        return Err(\"Not a postcode\");\n    }\n    Ok(())",
        ),
        FileEdit::new(
            "src/checkout/tests.rs",
            31,
            "    assert_eq!(error(\"\"), \"Required\");",
            "    assert_eq!(error(\"\"), \"Not a postcode\");\n    assert!(accepts(\"SW1A 1AA\"));",
        ),
    ]
}

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Decisions::new()),
        |decisions, _| {
            let review = DiffReview::new(files(), decisions.clone());
            SizedBox::new().width(480.0).child(review).into()
        },
    )
}

/// While it is written
pub fn writing() -> Widget {
    Widget::with_mounted_value(
        || Signal::new(Decisions::new()),
        |decisions, _| {
            let written = files().into_iter().take(2);
            let review = DiffReview::new(written, decisions.clone()).writing(true);
            SizedBox::new().width(480.0).child(review).into()
        },
    )
}
