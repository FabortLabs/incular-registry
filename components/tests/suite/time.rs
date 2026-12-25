//! What goes on by itself, and what reaches the system.

use crate::support::Harness;
use incular::{
    platform::TransferReadRequest, prelude::*, semantics::Role, widgets::ExcludeSemantics,
};
use incular_registry_components::ui::{
    clipboard::Clipboard,
    now::{Now, TimeZone, now},
    theme::Theme,
    timer::every,
};
use std::{cell::Cell, rc::Rc, time::Duration};

const SECOND: Duration = Duration::from_secs(1);

/// Time passes in steps as short as frames.
fn wait(app: &mut Harness, duration: Duration) {
    const FRAME: Duration = Duration::from_millis(16);
    let mut left = duration;
    while !left.is_zero() {
        app.advance(FRAME);
        left = left.saturating_sub(FRAME);
    }
}

fn shown(app: &Harness) -> Option<String> {
    app.nodes()
        .find_map(|node| (node.role == Role::Text).then(|| node.label.clone())?)
}

#[test]
fn a_timer_ticks_while_it_runs() {
    let (ticks, running) = (Signal::new(0), Signal::new(false));
    let (count, built) = (ticks.clone(), Rc::new(Cell::new(0)));
    let child = {
        let built = built.clone();
        Builder::new(move |_| {
            built.set(built.get() + 1);
            Text::new("child").into()
        })
    };
    let tick = move || count.update(|count| *count += 1);
    let mut app = Harness::new(Theme::light(), every(SECOND, running.clone(), tick, child));
    wait(&mut app, SECOND * 2);
    assert_eq!(ticks.get_untracked(), 0);
    running.set(true);
    wait(&mut app, SECOND * 7 / 2);
    assert_eq!(ticks.get_untracked(), 3);
    running.set(false);
    wait(&mut app, SECOND * 3);
    assert_eq!(ticks.get_untracked(), 3);
    running.set(true);
    wait(&mut app, SECOND * 3 / 2);
    assert_eq!(ticks.get_untracked(), 4);
    assert_eq!(built.get(), 1, "the child is not built again");
}

#[test]
fn less_motion_does_not_hurry_a_timer() {
    let ticks = Signal::new(0);
    let count = ticks.clone();
    let tick = move || count.update(|count| *count += 1);
    let timer = every(SECOND, Signal::new(true), tick, Text::new("child"));
    let mut app = Harness::new(Theme::light(), timer);
    app.reduce_motion();
    let before = ticks.get_untracked();
    wait(&mut app, SECOND * 4);
    let ticked = ticks.get_untracked() - before;
    assert!((3..=5).contains(&ticked), "{ticked} ticks in 4 seconds");
}

#[test]
fn the_time_is_that_of_the_zone() {
    let clock = || now(|now| Text::new(format!("{} {}", now.date(), now.local())).into());
    let zone = TimeZone::new(7200).stopped_at(86_400 * 2 - 3600);
    let app = Harness::new(Theme::light(), zone.scope(clock()));
    assert_eq!(shown(&app).as_deref(), Some("1970-01-03 176400"));
    let west = TimeZone::new(-3600).stopped_at(0);
    let app = Harness::new(Theme::light(), west.scope(clock()));
    assert_eq!(shown(&app).as_deref(), Some("1969-12-31 -3600"));
    assert_eq!(Now::new(5, 60).unix(), 5);
}

#[test]
fn the_time_goes_on() {
    let seen = Rc::new(Cell::new(0));
    let latest = seen.clone();
    let clock = now(move |now| {
        latest.set(now.unix());
        ExcludeSemantics::new(Text::new("clock")).into()
    });
    let mut app = Harness::new(Theme::light(), clock);
    let start = seen.get();
    assert!(start > 1_700_000_000, "it is the clock of the system");
    std::thread::sleep(SECOND);
    wait(&mut app, SECOND / 2);
    assert!(seen.get() > start);
}

#[test]
fn text_is_written_to_the_clipboard() {
    let result = Rc::new(Cell::new(None));
    let content = {
        let result = result.clone();
        Builder::new(move |context| {
            let (clipboard, result) = (Clipboard::of(context), result.clone());
            Listener::new(SizedBox::new().width(640.0).height(480.0))
                .on_pointer_down(move |_| {
                    result.set(Some(clipboard.write("hello")));
                })
                .into()
        })
    };
    let content = Widget::from(content);
    let mut without = Harness::new(Theme::light(), content.clone());
    without.click_at(Offset::new(300.0, 200.0));
    assert_eq!(result.get(), Some(false));
    let mut app = Harness::from_app([640, 480], move |context| {
        Clipboard::scope(context, Theme::light().scope(content.clone()))
    });
    app.click_at(Offset::new(300.0, 200.0));
    assert_eq!(result.get(), Some(true));
    let written = app.runtime.read_clipboard(TransferReadRequest::all());
    let written = written.expect("there is a clipboard");
    let text = written.plain_text_value().expect("it is text");
    assert_eq!(text.as_deref(), Some("hello"));
}
