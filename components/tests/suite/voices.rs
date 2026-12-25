//! The behaviour of the ElevenLabs components.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    elevenlabs::{
        conversation_bar::{BarAction, Call, ConversationBar},
        matrix::{Lights, Matrix, Pattern},
        mic_selector::MicSelector,
        pong::Pong,
        speech_input::{Heard, SpeechInput},
        voice_picker::{Voice, VoicePicker},
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::sized(
        Theme::light(),
        [640, 560],
        SizedBox::new()
            .width(440.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

fn value(app: &Harness, role: Role, label: &str) -> String {
    app.node(role, label).value.clone().unwrap_or_default()
}

#[test]
fn numbers_become_lights() {
    let one = Lights::from_rows(&[
        "  #  ", " ##  ", "  #  ", "  #  ", "  #  ", "  #  ", " ### ",
    ]);
    assert_eq!(Lights::number("1"), one);
    assert_eq!(Lights::number("x1"), one, "other letters are left out");
    let lit = |lights: &Lights, x, y| lights.get(x, y) > 0.0;
    let two = Lights::number("1:1");
    assert!(lit(&two, 6, 2) && !lit(&two, 6, 3), "the colon");
    assert!(
        !lit(&two, 99, 0) && !lit(&two, 0, 99),
        "outside there are none"
    );
}

#[test]
fn levels_rise_from_the_foot() {
    let lights = Lights::levels(&[0.0, 0.5, 1.0], 4);
    let high = |x| (0..4).filter(|y| lights.get(x, *y) > 0.0).count();
    assert_eq!([high(0), high(1), high(2)], [0, 2, 4]);
}

#[test]
fn every_pattern_always_shows_something() {
    for pattern in [
        Pattern::Loader,
        Pattern::Pulse,
        Pattern::Wave,
        Pattern::Snake,
    ] {
        for step in 0..20_u8 {
            let lights = pattern.at(f32::from(step) / 20.0);
            let light: f32 = (0..7)
                .flat_map(|x| (0..7).map(move |y| (x, y)))
                .map(|(x, y)| lights.get(x, y))
                .sum();
            assert!(light > 0.5, "{pattern:?} at {step}");
        }
    }
    let app = show(Matrix::moving("Busy", Pattern::Loader).dot(8.0));
    let size = app.node(Role::Image, "Busy").bounds.size;
    assert_eq!(size, Size::new(68.0, 68.0));
}

#[test]
fn a_game_of_pong_ends() {
    let mut app = show(Pong);
    let before = app.dump();
    app.settle();
    assert_eq!(app.dump(), before, "it waits to be started");
    app.click(Role::Button, "Play");
    app.key(Code::ArrowUp);
    app.hold(Code::ArrowUp, 5);
    for _ in 0..400 {
        app.settle();
        if app.find(Role::Text, "You lost").is_some() {
            break;
        }
    }
    assert!(app.find(Role::Text, "You lost").is_some(), "{}", app.dump());
    app.click(Role::Button, "Play");
    assert!(app.find(Role::Image, "Pong, 0 to 0").is_some());
}

#[test]
fn a_microphone_is_chosen_and_muted() {
    let (chosen, muted) = (Signal::new(0), Signal::new(false));
    let levels = Signal::new(vec![0.5; 8]);
    let names = ["Desk", "Headset"];
    let mut app = show(MicSelector::new(
        names,
        chosen.clone(),
        muted.clone(),
        levels,
    ));
    app.click(Role::Button, "Microphone");
    app.click(Role::Radio, "Headset");
    assert_eq!(chosen.get(), 1);
    app.click(Role::Button, "Mute");
    assert!(muted.get());
    assert_eq!(value(&app, Role::Button, "Microphone"), "Headset (muted)");
    let none: [&str; 0] = [];
    let app = show(MicSelector::new(
        none,
        chosen,
        muted,
        Signal::new(Vec::new()),
    ));
    assert_eq!(
        value(&app, Role::Button, "Microphone"),
        "No microphone (muted)"
    );
}

#[test]
fn a_voice_is_heard_found_and_chosen() {
    let (chosen, playing) = (Signal::new(None), Signal::new(None));
    let voices = [
        Voice::new("Carys", "Welsh, warm"),
        Voice::new("Sam", "Deep and slow"),
    ];
    let mut app = show(VoicePicker::new(voices, chosen.clone(), playing.clone()));
    app.click(Role::Button, "Voice");
    app.click(Role::Button, "Listen to Sam");
    assert_eq!((playing.get(), chosen.get()), (Some(1), None));
    app.click(Role::Button, "Stop Sam");
    assert_eq!(playing.get(), None);
    app.click(Role::TextField, "Search voices");
    app.text("slow");
    assert!(app.find(Role::Radio, "Carys").is_none());
    app.click(Role::Radio, "Sam");
    assert_eq!(chosen.get(), Some(1));
    assert!(
        app.find(Role::TextField, "Search voices").is_none(),
        "it closes"
    );
}

#[test]
fn a_call_starts_sends_and_ends() {
    let call = Signal::new(Call::Ended);
    let (muted, levels) = (Signal::new(false), Signal::new(vec![0.5; 8]));
    let actions = Rc::new(RefCell::new(Vec::new()));
    let (to, set) = (actions.clone(), call.clone());
    let act = move |action: BarAction| {
        set.set(match action {
            BarAction::End => Call::Ended,
            _ => Call::Connected,
        });
        to.borrow_mut().push(action);
    };
    let mut app = show(ConversationBar::new(
        "Help",
        call,
        muted.clone(),
        levels,
        act,
    ));
    app.click(Role::Button, "Mute");
    assert!(!muted.get(), "there is no call to mute");
    app.click(Role::Button, "Call");
    app.click(Role::Button, "Mute");
    assert!(muted.get());
    app.click(Role::Button, "Type");
    app.settle();
    app.click(Role::TextArea, "Message");
    app.text("Hello");
    app.click(Role::Button, "Send");
    app.click(Role::Button, "End");
    let said = [
        BarAction::Start,
        BarAction::Send("Hello".into()),
        BarAction::End,
    ];
    assert_eq!(*actions.borrow(), said);
}

#[test]
fn what_was_heard_is_used_or_dropped() {
    let (listening, heard) = (Signal::new(false), Signal::new(Heard::default()));
    let done = Rc::new(RefCell::new(Vec::new()));
    let to = done.clone();
    let input = SpeechInput::new(listening.clone(), heard.clone(), move |words| {
        to.borrow_mut().push(words);
    });
    let mut app = show(input);
    app.click(Role::Button, "Speak");
    assert!(listening.get());
    let words = Heard {
        certain: "Water the ".into(),
        maybe: "pears".into(),
    };
    heard.set(words.clone());
    app.settle();
    app.click(Role::Button, "Use these words");
    assert_eq!(*done.borrow(), ["Water the pears"]);
    app.click(Role::Button, "Speak");
    heard.set(words);
    app.settle();
    app.click(Role::Button, "Cancel");
    assert!(!listening.get() && heard.get() == Heard::default());
    assert_eq!(done.borrow().len(), 1);
}
