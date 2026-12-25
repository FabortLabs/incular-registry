use crate::ui::kokonutui::test_results::{Outcome, Suite, TestCase, TestResults};
use incular::prelude::*;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || {
            let passed = |name| TestCase::new(name, Outcome::Passed);
            [
                Suite::new(
                    "Cart",
                    [
                        passed("adds an item"),
                        passed("removes an item"),
                        TestCase::new(
                            "applies a discount once",
                            Outcome::Failed("expected 1800, got 1620".to_owned()),
                        ),
                        TestCase::new("rounds in yen", Outcome::Skipped),
                    ],
                ),
                Suite::new(
                    "Address",
                    [passed("needs a street"), passed("knows its country")],
                ),
            ]
        },
        |suites, _| {
            SizedBox::new()
                .width(400.0)
                .child(TestResults::new("cargo test", suites.clone(), || {}))
                .into()
        },
    )
}
