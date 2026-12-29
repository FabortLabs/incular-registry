use crate::ui::{
    drawing::scatter,
    elevenlabs::transcriber::{Recording, Transcriber},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const NOTE: &str = "Remind me to call the printer about the new menus. The paper should be \
    a little thicker, and the prices go on the back.";

fn example(start: Recording) -> Widget {
    Widget::with_mounted_value(
        move || {
            let busy = Signal::new(start == Recording::Running);
            let levels = Signal::new((0..40).map(|at| scatter(at) * 0.6).collect::<Vec<_>>());
            (Signal::new(start.clone()), levels, busy, Signal::new(0_u16))
        },
        |(recording, levels, busy, tick), _| {
            let (own, run, count) = (recording.clone(), busy.clone(), tick.clone());
            let toggle = move || {
                let running = own.get_untracked() == Recording::Running;
                count.set(0);
                run.set(true);
                own.set(if running {
                    Recording::Processing
                } else {
                    Recording::Running
                });
            };
            let card =
                Transcriber::new(recording.clone(), levels.clone(), toggle).shortcut("Alt Space");
            let (own, levels) = (recording.clone(), levels.clone());
            let (run, tick) = (busy.clone(), tick.clone());
            // Stands in for a microphone, and for what hears the words.
            let hear = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                if own.get_untracked() == Recording::Running {
                    let level = |at| scatter(now.wrapping_mul(7).wrapping_add(at)) * 0.7;
                    levels.set((0..40).map(level).collect());
                } else if now > 15 {
                    run.set(false);
                    own.set(Recording::Done {
                        text: NOTE.into(),
                        took: Duration::from_millis(1240),
                    });
                }
            };
            let card = every(Duration::from_millis(90), busy.clone(), hear, card);
            SizedBox::new().width(460.0).child(card).into()
        },
    )
}

pub fn preview() -> Widget {
    example(Recording::Running)
}

/// Transcribed
pub fn done() -> Widget {
    example(Recording::Done {
        text: NOTE.into(),
        took: Duration::from_millis(1240),
    })
}

/// Failed
pub fn failed() -> Widget {
    example(Recording::Failed(
        "The microphone is not allowed. Turn it on in the settings of your computer.".into(),
    ))
}
