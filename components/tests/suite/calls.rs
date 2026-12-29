//! ElevenLabs UI's blocks: calls, chats, transcribers and the speaker.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    elevenlabs::{
        audio_player::{Playback, Track},
        conversation_bar::{BarAction, Call},
        live_transcriber::LiveTranscriber,
        message::Sender,
        speaker::{Record, Speaker},
        speech_input::Heard,
        transcriber::{Recording, Transcriber},
        voice_button::{VoiceButton, VoiceState},
        voice_call::VoiceCall,
        voice_chat::{Said, VoiceChat},
        voice_panel::VoicePanel,
    },
    theme::Theme,
};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
    time::Duration,
};

type Told = Rc<RefCell<Vec<BarAction>>>;

fn told() -> (Told, impl Fn(BarAction) + 'static) {
    let told = Told::default();
    let own = told.clone();
    (told, move |action| own.borrow_mut().push(action))
}

fn show(child: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), child)
}

#[test]
fn a_call_starts_waits_and_ends() {
    let (told, tell) = told();
    let call = Signal::new(Call::Ended);
    let card = VoiceCall::new("Care", "Ask", call.clone(), Signal::new(0.0), tell);
    let mut harness = show(card);
    harness.click(Role::Button, "Start call");
    call.set(Call::Connecting);
    harness.advance(Duration::from_millis(50));
    harness.click(Role::Button, "Start call");
    assert_eq!(*told.borrow(), [BarAction::Start]);
    call.set(Call::Connected);
    harness.advance(Duration::from_millis(50));
    assert!(harness.dump().contains("Connected"));
    harness.click(Role::Button, "End call");
    assert_eq!(*told.borrow(), [BarAction::Start, BarAction::End]);
}

#[test]
fn a_chat_sends_what_is_typed_and_copies_an_answer() {
    let (told, tell) = told();
    let messages = Signal::new(Vec::new());
    let (call, level) = (Signal::new(Call::Ended), Signal::new(0.0));
    let mut harness = show(VoiceChat::new("Care", messages.clone(), call, level, tell));
    assert!(harness.dump().contains("Start a conversation"));
    harness.click(Role::Button, "Send");
    harness.click(Role::TextField, "Message");
    harness.text("  Hello ");
    harness.key(Code::Enter);
    assert_eq!(*told.borrow(), [BarAction::Send("Hello".into())]);

    messages.update(|messages| {
        messages.push(Said {
            sender: Sender::User,
            text: "Hello".into(),
        });
        messages.push(Said {
            sender: Sender::Assistant,
            text: "Hi there".into(),
        });
    });
    harness.advance(Duration::from_millis(50));
    let copies = harness
        .nodes()
        .filter(|node| node.label.as_deref() == Some("Copy"));
    assert_eq!(copies.count(), 1);
}

#[test]
fn a_transcriber_records_and_shows_the_text_or_why_there_is_none() {
    let recording = Signal::new(Recording::Ready);
    let pressed = Rc::new(Cell::new(0));
    let own = pressed.clone();
    let card = Transcriber::new(recording.clone(), Signal::new(vec![0.5]), move || {
        own.set(own.get() + 1);
    });
    let mut harness = show(card);
    harness.click(Role::Button, "Record");
    recording.set(Recording::Running);
    harness.advance(Duration::from_millis(50));
    harness.click(Role::Button, "Stop");
    recording.set(Recording::Processing);
    harness.advance(Duration::from_millis(50));
    harness.click(Role::Button, "Record");
    assert_eq!(pressed.get(), 2);
    recording.set(Recording::Done {
        text: "A note".into(),
        took: Duration::from_millis(1240),
    });
    harness.advance(Duration::from_millis(50));
    assert!(harness.dump().contains("A note") && harness.dump().contains("1.24 s"));
    recording.set(Recording::Failed("No microphone".into()));
    harness.advance(Duration::from_millis(50));
    assert!(harness.dump().contains("No microphone"));
}

#[test]
fn a_live_transcriber_starts_and_shows_the_words() {
    let (told, tell) = told();
    let (call, heard) = (Signal::new(Call::Ended), Signal::new(Heard::default()));
    let page = LiveTranscriber::new(
        call.clone(),
        heard.clone(),
        Signal::new(None),
        ["English"],
        tell,
    );
    let mut harness = show(page);
    harness.click(Role::Button, "Start transcribing");
    call.set(Call::Connected);
    harness.advance(Duration::from_millis(50));
    assert!(harness.dump().contains("Say something"));
    heard.set(Heard {
        certain: "The tide".into(),
        maybe: "comes in".into(),
    });
    harness.advance(Duration::from_millis(50));
    assert!(harness.dump().contains("The tide comes in"));
    harness.click(Role::Button, "Stop");
    assert_eq!(*told.borrow(), [BarAction::Start, BarAction::End]);
}

#[test]
fn a_panel_says_why_nothing_was_understood() {
    let button = VoiceButton::new("Speak", VoiceState::Error);
    let panel = VoicePanel::new("Name", "Say it", button, SizedBox::shrink());
    let harness = show(panel.error(Some("Too quiet".into())));
    assert!(harness.dump().contains("Too quiet"));
}

#[test]
fn a_speaker_goes_through_its_records_and_its_tape_is_pulled() {
    let record = |name: &str| {
        let track = Track::new(name, Duration::from_secs(100));
        Record::new(track, "Someone", vec![0.5; 100])
    };
    let playback = Playback {
        position: Signal::new(50.0),
        ..Playback::default()
    };
    let speaker = Speaker::new(
        [record("One"), record("Two")],
        playback.clone(),
        Signal::new(0.5),
        Signal::new(0.0),
    );
    let speaker = Center::new(SizedBox::new().width(420.0).child(speaker));
    let mut harness = show(speaker);
    // 100 bars are 500 wide, so a second is 5.
    let tape = center(harness.node(Role::Slider, "Position").bounds);
    harness.drag(tape, Offset::new(tape.x - 50.0, tape.y));
    assert!((playback.position.get_untracked() - 60.0).abs() < 1e-6);

    harness.click(Role::Button, "Previous");
    assert_eq!(playback.track.get_untracked(), 1);
    assert!(playback.position.get_untracked() < 1e-9);
    harness.click(Role::Button, "Next");
    assert_eq!(playback.track.get_untracked(), 0);
    harness.click(Role::Button, "Play");
    assert!(playback.playing.get_untracked());
}

#[test]
fn a_speaker_without_records_does_nothing() {
    let playback = Playback::default();
    let speaker = Speaker::new([], playback.clone(), Signal::new(0.0), Signal::new(0.0));
    let mut harness = show(speaker);
    harness.click(Role::Button, "Next");
    assert_eq!(playback.track.get_untracked(), 0);
    assert!(harness.dump().contains("No record"));
}
