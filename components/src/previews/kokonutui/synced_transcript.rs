use crate::ui::{
    kokonutui::synced_transcript::{Said, SyncedTranscript},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(Duration::from_millis(5600)), Signal::new(false)),
        |(time, playing), _| {
            let second = Duration::from_secs;
            let said = [
                Said::new(
                    "Mara",
                    "So you walked the whole coast in one summer?",
                    second(0),
                    second(4),
                ),
                Said::new(
                    "Jonas",
                    "Nearly. I left out the harbour, because the bridge was closed.",
                    second(4),
                    second(9),
                ),
                Said::new("Mara", "And would you do it again?", second(9), second(11)),
            ];
            let transcript = SyncedTranscript::new(said, time.clone(), playing.clone());
            // Stands in for the recording.
            let (clock, stop) = (time.clone(), playing.clone());
            let step = Duration::from_millis(100);
            let tick = move || {
                let next = clock.get_untracked() + step;
                if next >= second(11) {
                    stop.set(false);
                    clock.set(Duration::ZERO);
                } else {
                    clock.set(next);
                }
            };
            let transcript = SizedBox::new().width(400.0).child(transcript);
            every(step, playing.clone(), tick, transcript)
        },
    )
}
