use crate::ui::{
    elevenlabs::speech_input::{Heard, SpeechInput},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

pub fn preview() -> Widget {
    let (listening, heard) = (Signal::new(true), Signal::new(said(3)));
    let input = SpeechInput::new(listening.clone(), heard.clone(), |_| {});
    // Your speech recognition sets the words; here, they are always the same.
    let listen = move || {
        if listening.get() {
            let count = heard.get().text().split_whitespace().count();
            heard.set(said(count + 1));
        }
    };
    every(Duration::from_millis(350), Signal::new(true), listen, input)
}

fn said(count: usize) -> Heard {
    let words = "Remind me to water the pears when I am back from the harbour";
    let words: Vec<&str> = words.split(' ').take(count).collect();
    let certain = words.len().saturating_sub(2);
    Heard {
        certain: words[..certain].join(" "),
        maybe: words[certain..].join(" "),
    }
}
