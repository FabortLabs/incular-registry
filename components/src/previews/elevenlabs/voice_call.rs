use crate::ui::{
    drawing::scatter,
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        voice_call::VoiceCall,
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

fn example(start: Call) -> Widget {
    Widget::with_mounted_value(
        move || {
            let on = Signal::new(start != Call::Ended);
            (
                Signal::new(start),
                Signal::new(0.2_f32),
                on,
                Signal::new(0_u16),
            )
        },
        |(call, level, on, tick), _| {
            let (act, run) = (call.clone(), on.clone());
            let card = VoiceCall::new(
                "Customer care",
                "Ask about an order",
                call.clone(),
                level.clone(),
                move |action| {
                    let starts = action == BarAction::Start;
                    act.set(if starts {
                        Call::Connecting
                    } else {
                        Call::Ended
                    });
                    run.set(starts);
                },
            );
            let (call, level, tick) = (call.clone(), level.clone(), tick.clone());
            // Stands in for the agent, who answers after a while.
            let talk = move || {
                let now = tick.get_untracked().wrapping_add(1);
                tick.set(now);
                if now.is_multiple_of(12) && call.get_untracked() == Call::Connecting {
                    call.set(Call::Connected);
                }
                if call.get_untracked() == Call::Connected {
                    level.set(scatter(now));
                }
            };
            let card = every(Duration::from_millis(120), on.clone(), talk, card);
            SizedBox::new().width(340.0).child(card).into()
        },
    )
}

pub fn preview() -> Widget {
    example(Call::Ended)
}

/// Connected
pub fn connected() -> Widget {
    example(Call::Connected)
}
