use crate::ui::{
    elevenlabs::transcript_viewer::{TimedWord, TranscriptViewer},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const TEXT: &str = "We opened the first shop in a garage with two chairs and one \
    very loud coffee machine. Nobody could hear their order, so we wrote every name \
    on the cup, and that is how people learned who their neighbors were.";

pub fn preview() -> Widget {
    Widget::with_mounted_value(
        || (Signal::new(4.2), Signal::new(false)),
        |(position, playing), _| {
            let mut from = Duration::from_millis(200);
            let words = TEXT.split_whitespace().map(|word| {
                let letters = u32::try_from(word.len()).unwrap_or(1);
                let to = from + Duration::from_millis(55) * letters + Duration::from_millis(60);
                let said = TimedWord {
                    text: word.into(),
                    from,
                    to,
                };
                // A sentence ends with a breath.
                let breath = if word.ends_with(['.', ',']) { 350 } else { 30 };
                from = to + Duration::from_millis(breath);
                said
            });
            let words: Vec<_> = words.collect();
            let end = words.last().map_or(0.0, |word| word.to.as_secs_f64());
            let viewer = TranscriptViewer::new(words, position.clone(), playing.clone());
            let (at, stop) = (position.clone(), playing.clone());
            let play = move || {
                let next = at.get_untracked() + 0.1;
                at.set(next.min(end));
                if next >= end {
                    stop.set(false);
                }
            };
            every(Duration::from_millis(100), playing.clone(), play, viewer)
        },
    )
}
