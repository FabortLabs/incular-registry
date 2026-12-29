//! ElevenLabs UI's players and waveforms.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    elevenlabs::{
        audio_player::{AudioPlayer, Playback, Track},
        live_waveform::{Hearing, LiveWaveform, WaveLayout},
        scrub_bar::{ScrubBar, seconds},
        transcript_viewer::{TimedWord, TranscriptViewer, words},
    },
    theme::Theme,
};
use std::time::Duration;

const fn ms(time: u64) -> Duration {
    Duration::from_millis(time)
}

#[test]
fn a_scrub_bar_moves_with_keys_and_the_pointer_and_says_the_time() {
    let position = Signal::new(60.0);
    let bar = ScrubBar::new("Talk", position.clone(), Duration::from_secs(120));
    let mut harness = Harness::new(Theme::light(), bar);
    let node = harness.node(Role::Slider, "Talk");
    assert_eq!(node.value.as_deref(), Some("1:00 of 2:00"));
    let bounds = node.bounds;
    harness.key(Code::Tab);
    harness.key(Code::ArrowRight);
    assert!((position.get_untracked() - 61.0).abs() < 1e-9);
    harness.click_at(Offset::new(
        bounds.origin.x + bounds.size.width - 1.0,
        center(bounds).y,
    ));
    assert!((position.get_untracked() - 120.0).abs() < 1e-9);
}

#[test]
fn what_is_no_time_is_none() {
    assert_eq!(seconds(f64::NAN), Duration::ZERO);
    assert_eq!(seconds(-3.0), Duration::ZERO);
    assert_eq!(seconds(1.5), ms(1500));
}

#[test]
fn letters_with_times_become_words() {
    let letters = "Hi  you".chars().zip(0_u64..);
    let letters = letters.map(|(letter, at)| (letter, ms(at * 100), ms(at * 100 + 100)));
    let word = |text: &str, from, to| TimedWord {
        text: text.into(),
        from: ms(from),
        to: ms(to),
    };
    assert_eq!(words(letters), [word("Hi", 0, 200), word("you", 400, 700)]);
    assert!(words([]).is_empty());
}

#[test]
fn a_transcript_starts_again_from_its_end() {
    let (position, playing) = (Signal::new(1.0), Signal::new(false));
    let word = TimedWord {
        text: "Hello".into(),
        from: ms(100),
        to: ms(1000),
    };
    let viewer = TranscriptViewer::new([word], position.clone(), playing.clone());
    let mut harness = Harness::new(Theme::light(), viewer);
    harness.click(Role::Button, "Play");
    assert!(playing.get_untracked());
    assert!(position.get_untracked() < 1e-9);
    harness.click(Role::Button, "Pause");
    assert!(!playing.get_untracked());
}

#[test]
fn an_audio_player_changes_tracks_and_speed() {
    let playback = Playback::default();
    let tracks = [
        Track::new("One", Duration::from_secs(10)),
        Track::new("Two", Duration::from_secs(20)),
    ];
    let player = AudioPlayer::new(tracks, playback.clone());
    let player = Align::new(Alignment::TOP_CENTER, player);
    let mut harness = Harness::new(Theme::light(), player);
    playback.position.set(4.0);
    harness.click(Role::Button, "Two");
    assert_eq!(playback.track.get_untracked(), 1);
    assert!(playback.playing.get_untracked());
    assert!(playback.position.get_untracked() < 1e-9);

    harness.click(Role::Button, "Speed: 1×");
    harness.settle();
    harness.click(Role::Radio, "2×");
    assert!((playback.speed.get_untracked() - 2.0).abs() < 1e-9);
    playback.advance(Duration::from_secs(3), Duration::from_secs(20));
    assert!((playback.position.get_untracked() - 6.0).abs() < 1e-9);
    playback.advance(Duration::from_secs(9), Duration::from_secs(20));
    assert!(!playback.playing.get_untracked());
    assert!(playback.position.get_untracked() < 1e-9);
}

#[test]
fn a_player_with_nothing_to_play_is_disabled() {
    let playback = Playback::default();
    let player = AudioPlayer::new([], playback.clone());
    let mut harness = Harness::new(Theme::light(), player);
    harness.click(Role::Button, "Play");
    assert!(!playback.playing.get_untracked());
}

#[test]
fn a_waveform_says_whether_it_listens() {
    for (hearing, said) in [
        (Hearing::Off, "Off"),
        (Hearing::Live, "Listening"),
        (Hearing::Processing, "Processing"),
    ] {
        for layout in [WaveLayout::Mirrored, WaveLayout::Scrolling] {
            let levels = Signal::new(vec![0.2, f32::NAN, 4.0]);
            let wave = LiveWaveform::new("Microphone", levels, hearing).layout(layout);
            let wave = SizedBox::new().width(300.0).height(60.0).child(wave);
            let harness = Harness::new(Theme::light(), wave);
            let node = harness.node(Role::Image, "Microphone");
            assert_eq!(node.value.as_deref(), Some(said));
        }
    }
}
