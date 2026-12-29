use crate::ui::{
    elevenlabs::{
        conversation_bar::{BarAction, Call},
        message::Sender,
        voice_chat::{Said, VoiceChat},
    },
    timer::every,
};
use incular::prelude::*;
use std::time::Duration;

const ANSWERS: [&str; 3] = [
    "I found it. Your order left this morning and arrives on Thursday.",
    "Yes, you can still change the address. Which one should it go to?",
    "Done. You will get an email in a minute.",
];

fn said(sender: Sender, text: &str) -> Said {
    Said {
        sender,
        text: text.into(),
    }
}

fn example(bar: bool, start: &[(Sender, &'static str)]) -> Widget {
    let start: Vec<_> = start.iter().map(|(who, text)| said(*who, text)).collect();
    Widget::with_mounted_value(
        move || {
            let call = Signal::new(if bar { Call::Connected } else { Call::Ended });
            let muted = (
                Signal::new(false),
                Signal::new(vec![0.3, 0.6, 0.4, 0.8, 0.5]),
            );
            let thinking = Signal::new(false);
            (
                Signal::new(start.clone()),
                call,
                Signal::new(0.3),
                muted,
                thinking,
            )
        },
        move |(messages, call, level, (muted, levels), thinking), _| {
            let (list, act, think) = (messages.clone(), call.clone(), thinking.clone());
            let chat = VoiceChat::new(
                "Customer care",
                messages.clone(),
                call.clone(),
                level.clone(),
                move |action| match action {
                    BarAction::Start => {
                        act.set(Call::Connected);
                    }
                    BarAction::End => {
                        act.set(Call::Ended);
                    }
                    BarAction::Send(text) => {
                        list.update(|list| list.push(said(Sender::User, &text)));
                        think.set(true);
                    }
                },
            );
            let chat = if bar {
                chat.bar(muted.clone(), levels.clone())
            } else {
                chat
            };
            let (list, think) = (messages.clone(), thinking.clone());
            let answer = move || {
                think.set(false);
                let text = ANSWERS[list.get_untracked().len() / 2 % ANSWERS.len()];
                list.update(|list| list.push(said(Sender::Assistant, text)));
            };
            let chat = every(Duration::from_millis(900), thinking.clone(), answer, chat);
            SizedBox::new()
                .width(440.0)
                .height(430.0)
                .child(chat)
                .into()
        },
    )
}

pub fn preview() -> Widget {
    example(
        false,
        &[
            (Sender::User, "Where is my order?"),
            (Sender::Assistant, "Let me look. Is it the one from Monday?"),
            (Sender::User, "Yes, the lamp"),
            (Sender::Assistant, ANSWERS[0]),
        ],
    )
}

/// Empty
pub fn empty() -> Widget {
    example(false, &[])
}

/// With a call bar
pub fn with_bar() -> Widget {
    example(
        true,
        &[
            (
                Sender::Assistant,
                "Hi, this is customer care. How can I help?",
            ),
            (Sender::User, "Can I still change the address?"),
        ],
    )
}
