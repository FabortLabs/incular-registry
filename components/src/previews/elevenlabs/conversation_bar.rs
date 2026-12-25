use crate::ui::{
    elevenlabs::conversation_bar::{BarAction, Call, ConversationBar},
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn sample(call: Call) -> Widget {
    let (call, levels) = (Signal::new(call), Signal::new(vec![0.4; 40]));
    let to = call.clone();
    let act = move |action| match action {
        BarAction::Start => {
            to.set(Call::Connected);
        }
        BarAction::End => {
            to.set(Call::Ended);
        }
        BarAction::Send(_) => {}
    };
    let bar = ConversationBar::new(
        "Customer support",
        call,
        Signal::new(false),
        levels.clone(),
        act,
    );
    // Your audio code sets the levels; here, waves stand in for a voice.
    let time = Signal::new(0.0_f32);
    let listen = move || {
        time.update(|time| *time += 0.1);
        let time = time.get_untracked();
        let level = |bar: u8| {
            let bar = f32::from(bar);
            let wave = bar.mul_add(0.8, time * 6.0).sin() * bar.mul_add(-0.3, time * 2.7).cos();
            wave.mul_add(0.4, 0.45)
        };
        levels.set((0..40).map(level).collect());
    };
    every(Duration::from_millis(100), Signal::new(true), listen, bar)
}

pub fn preview() -> Widget {
    sample(Call::Connected)
}

/// Before the call
pub fn ended() -> Widget {
    sample(Call::Ended)
}
