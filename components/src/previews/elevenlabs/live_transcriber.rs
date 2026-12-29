use crate::ui::{
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        live_transcriber::LiveTranscriber,
        speech_input::Heard,
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const SPEECH: &str = "The tide comes in twice a day here. In the morning the boats leave \
    with it, and by the evening they are back with whatever the sea was willing to give.";

/// What is heard of the first words. The last few may still change.
fn heard(count: usize) -> Heard {
    let words: Vec<_> = SPEECH.split_whitespace().take(count).collect();
    let (certain, maybe) = words.split_at(count.saturating_sub(3).min(words.len()));
    Heard {
        certain: certain.join(" "),
        maybe: maybe.join(" "),
    }
}

fn example(start: Call, words: usize) -> Widget {
    Widget::with_mounted_value(
        move || {
            let on = Signal::new(start != Call::Ended);
            let language = Signal::new(None);
            (Signal::new(start), Signal::new(words), on, language)
        },
        move |(call, count, on, language), _| {
            let (act, run, zero) = (call.clone(), on.clone(), count.clone());
            let languages = ["English", "French", "German", "Japanese", "Spanish"];
            let page = LiveTranscriber::new(
                call.clone(),
                Signal::new(heard(count.get())),
                language.clone(),
                languages,
                move |action| {
                    let starts = action == BarAction::Start;
                    zero.set(0);
                    act.set(if starts {
                        Call::Connecting
                    } else {
                        Call::Ended
                    });
                    run.set(starts);
                },
            );
            let (call, count) = (call.clone(), count.clone());
            let hear = move || {
                let most = SPEECH.split_whitespace().count() + 4;
                call.set(Call::Connected);
                count.update(|count| *count = (*count + 1).min(most));
            };
            let page = every(Duration::from_millis(350), on.clone(), hear, page);
            SizedBox::new()
                .width(480.0)
                .height(360.0)
                .child(page)
                .into()
        },
    )
}

pub fn preview() -> Widget {
    example(Call::Ended, 0)
}

/// Listening
pub fn listening() -> Widget {
    example(Call::Connected, 19)
}
