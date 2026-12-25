use crate::ui::{
    kokonutui::code_run::{CodeRun, RunState},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const CODE: &str = "let nights = [82, 91, 78];
let total: u32 = nights.iter().sum();
println!(\"{} on average\", total / 3);";

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(RunState::Ready), Signal::new(false)),
        |(state, running), _| {
            let (start, go) = (state.clone(), running.clone());
            let code = CodeRun::new("average.rs", CODE, move || {
                start.set(RunState::Running);
                go.set(true);
            });
            let done = matches!(state.get(), RunState::Done(_));
            let output = if done { "83 on average" } else { "" };
            let code = code.output(output).state(state.get());
            let code = SizedBox::new().width(400.0).child(code);
            // Stands in for a sandbox that runs it.
            let time = Duration::from_millis(1200);
            let (end, stop) = (state.clone(), running.clone());
            let tick = move || {
                stop.set(false);
                end.set(RunState::Done(time));
            };
            every(time, running.clone(), tick, code)
        },
    )
}

/// It ran
pub fn done() -> Widget {
    let code = CodeRun::new("average.rs", CODE, || {})
        .output("83 on average")
        .state(RunState::Done(Duration::from_millis(800)));
    SizedBox::new().width(400.0).child(code).into()
}

/// It failed
pub fn failed() -> Widget {
    let code = CodeRun::new("average.rs", "let nights = [];\nnights.sum()", || {})
        .output("error[E0282]: type annotations needed")
        .state(RunState::Failed);
    SizedBox::new().width(400.0).child(code).into()
}
