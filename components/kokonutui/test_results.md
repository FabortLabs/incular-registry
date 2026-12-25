# Test results

The results of a test run, by suite, with what failed first.

```sh
cargo incular add kokonutui/test_results
```

- Works with incular 0.1.6
- Also adds: button, code_block, collapsible, letters, marks, theme

## Usage

```rust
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
```

## ui/kokonutui/test_results.rs

```rust
//! The results of a test run, by suite, with what failed first.

use super::super::{
    button::{Button, ButtonSize, ButtonVariant},
    code_block::code_style,
    collapsible::Collapsible,
    letters::position,
    marks::{Mark, mark},
    theme::{Theme, hex},
};
use incular::prelude::*;
use std::rc::Rc;

/// How a test went.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Outcome {
    Passed,
    Skipped,
    /// With what it said.
    Failed(String),
}

/// A name and how it went.
#[derive(Clone, Debug)]
pub struct TestCase {
    name: String,
    outcome: Outcome,
}

impl TestCase {
    #[must_use]
    pub fn new(name: impl Into<String>, outcome: Outcome) -> Self {
        Self {
            name: name.into(),
            outcome,
        }
    }
}

#[derive(Clone)]
pub struct Suite {
    name: String,
    cases: Vec<TestCase>,
    open: Signal<bool>,
}

impl Suite {
    /// It is open from the start if one of its tests failed.
    #[must_use]
    pub fn new(name: impl Into<String>, cases: impl IntoIterator<Item = TestCase>) -> Self {
        let cases: Vec<_> = cases.into_iter().collect();
        let failed = cases
            .iter()
            .any(|case| matches!(case.outcome, Outcome::Failed(_)));
        Self {
            name: name.into(),
            cases,
            open: Signal::new(failed),
        }
    }
}

#[derive(Clone)]
pub struct TestResults {
    command: String,
    suites: Rc<[Suite]>,
    on_rerun: Rc<dyn Fn()>,
}

const GREEN: Color = hex(0x0022_c55e);
const RED: Color = hex(0x00ef_4444);

impl TestResults {
    #[must_use]
    pub fn new(
        command: impl Into<String>,
        suites: impl IntoIterator<Item = Suite>,
        on_rerun: impl Fn() + 'static,
    ) -> Self {
        Self {
            command: command.into(),
            suites: suites.into_iter().collect(),
            on_rerun: Rc::new(on_rerun),
        }
    }

    /// How many tests passed, failed and were skipped.
    fn counts<'a>(cases: impl Iterator<Item = &'a TestCase>) -> [usize; 3] {
        let mut counts = [0; 3];
        for case in cases {
            let place = match case.outcome {
                Outcome::Passed => 0,
                Outcome::Failed(_) => 1,
                Outcome::Skipped => 2,
            };
            counts[place] += 1;
        }
        counts
    }

    fn case(case: &TestCase, theme: &Theme) -> Widget {
        let (sign, color) = match case.outcome {
            Outcome::Passed => (Mark::Done, GREEN),
            Outcome::Failed(_) => (Mark::Failed, RED),
            Outcome::Skipped => (Mark::Info, theme.muted_foreground),
        };
        let name = Text::new(case.name.clone()).style(Theme::text(theme.foreground));
        let line = Row::new([mark(sign, 16.0, color), Expanded::new(name).into()]).spacing(8.0);
        let Outcome::Failed(said) = &case.outcome else {
            return line.into();
        };
        let said = Container::new()
            .padding(EdgeInsets::all(10.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(Text::new(said.clone()).style(code_style(theme.destructive_text())));
        let said = Padding::new(EdgeInsets::only(24.0, 0.0, 0.0, 0.0), said);
        Column::new([Widget::from(line), said.into()])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(6.0)
            .into()
    }

    fn suite(suite: &Suite) -> Widget {
        let [passed, _, _] = Self::counts(suite.cases.iter());
        let title = format!("{} · {passed} of {}", suite.name, suite.cases.len());
        let mut cases = suite.cases.clone();
        cases.sort_by_key(|case| !matches!(case.outcome, Outcome::Failed(_)));
        Collapsible::new(title, suite.open.clone(), move || {
            let cases = cases.clone();
            Builder::new(move |context| {
                let theme = Theme::of(context);
                Column::new(cases.iter().map(|case| Self::case(case, &theme)))
                    .main_axis_size(MainAxisSize::Min)
                    .cross_axis_alignment(CrossAxisAlignment::Stretch)
                    .spacing(8.0)
                    .into()
            })
            .into()
        })
        .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let all = self.suites.iter().flat_map(|suite| &suite.cases);
        let counts = Self::counts(all);
        let colors = [GREEN, RED, theme.input];
        let shares = counts.iter().zip(colors).filter(|(count, _)| **count > 0);
        let bar = Row::new(shares.map(|(count, color)| {
            let part = Container::new().height(6.0).color(color);
            Expanded::new(part).flex(u32::try_from(*count).unwrap_or(u32::MAX))
        }))
        .spacing(2.0);
        let bar = ClipRRect::new(BorderRadius::circular(3.0), bar);
        let [passed, failed, skipped] = counts.map(position);
        let said = format!("{passed} passed, {failed} failed, {skipped} skipped");
        let said = Text::new(said).style(Theme::small(theme.muted_foreground));
        let command = Text::new(self.command.clone())
            .style(code_style(theme.foreground))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        let rerun = self.on_rerun.clone();
        let rerun = Button::new("Run again")
            .variant(ButtonVariant::Outline)
            .size(ButtonSize::Small)
            .on_press(move || rerun());
        let head = Row::new([Widget::from(Expanded::new(command)), rerun.into()]).spacing(12.0);
        let parts = [head.into(), Widget::from(bar), said.into()]
            .into_iter()
            .chain(self.suites.iter().map(Self::suite));
        let parts = Column::new(parts)
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(10.0);
        Container::new()
            .padding(EdgeInsets::all(16.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(Border::new(1.0, theme.border))
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(parts)
            .into()
    }
}

impl From<TestResults> for Widget {
    fn from(value: TestResults) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Kokonut UI, <https://github.com/kokonut-labs/kokonutui>, under the MIT License:
//
// Copyright (c) 2025 kokonutUI
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
