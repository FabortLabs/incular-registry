use crate::ui::{
    code_block::CodeBlock,
    icons::lucide,
    trace::{Trace, TraceStatus, TraceStep},
    vector::vector,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Trace::new(
        "What the assistant did",
        [
            TraceStep::new("Read the settings")
                .detail("120 ms")
                .icon(|color| vector(lucide::FILE_CODE, 16.0, color)),
            TraceStep::new("Ran the tests")
                .detail("4.1 s")
                .icon(|color| vector(lucide::TERMINAL, 16.0, color))
                .content(|| CodeBlock::new("running 24 tests\ntest result: ok. 24 passed").into())
                .open(true),
            TraceStep::new("Writing the summary")
                .icon(|color| vector(lucide::PENCIL, 16.0, color))
                .status(TraceStatus::Running),
            TraceStep::new("Open a pull request")
                .icon(|color| vector(lucide::GIT_BRANCH, 16.0, color))
                .status(TraceStatus::Pending),
        ],
    )
    .into()
}

/// Failed step
pub fn failed() -> Widget {
    Trace::new(
        "The deployment",
        [
            TraceStep::new("Built the image").detail("38 s"),
            TraceStep::new("Pushed to the registry")
                .detail("exit code 1")
                .status(TraceStatus::Failed)
                .content(|| CodeBlock::new("denied: the token has expired").into())
                .open(true),
        ],
    )
    .into()
}

/// Nested
///
/// A step can have steps of its own.
pub fn nested() -> Widget {
    Trace::new(
        "The research",
        [
            TraceStep::new("Looked for sources")
                .detail("3 searches")
                .icon(|color| vector(lucide::GLOBE, 16.0, color))
                .content(|| {
                    let searches = ["lakes near the city", "bus line 12", "water quality"];
                    Trace::new("Searches", searches.map(TraceStep::new)).into()
                })
                .open(true),
            TraceStep::new("Compared the results")
                .icon(|color| vector(lucide::LIST_TODO, 16.0, color)),
        ],
    )
    .into()
}
