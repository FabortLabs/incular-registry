//! The behaviour of the components ported from Motion Primitives, Prompt Kit,
//! Fancy Components, Kokonut UI and Chanhdai.

use crate::support::{Harness, center};
use incular::{
    prelude::*,
    semantics::{CheckedState, Role},
};
use incular_registry_components::ui::{
    letters::{Split, Stagger, count, letters, right_to_left},
    motionprimitives::{
        animated_background::AnimatedBackground,
        dock::{Dock, DockItem},
        sliding_number::SlidingNumber,
        text_effect::TextEffect,
        text_scramble::scrambled,
        toolbar_expandable::{Tool, ToolbarExpandable},
        transition_panel::TransitionPanel,
    },
    promptkit::{
        chain_of_thought::{ChainOfThought, Thought},
        chat_container::ChatContainer,
        feedback_bar::{Feedback, FeedbackBar},
        file_upload::FileUpload,
        prompt_input::PromptInput,
        prompt_suggestion::{PromptSuggestion, find},
        reasoning::Reasoning,
        response_stream::{Appearance, ResponseStream},
        source::{Source, site},
        steps::Steps,
        system_message::{Notice, SystemMessage},
        thinking_bar::ThinkingBar,
        tool::{Tool as UsedTool, ToolState},
    },
    theme::Theme,
};
use std::{path::PathBuf, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

/// Shows what `build` returns, rebuilt when a signal it reads changes.
fn live(build: impl Fn() -> Widget + 'static) -> Harness {
    show(Builder::new(move |_| build()))
}

fn labels(app: &Harness) -> Vec<&str> {
    app.nodes()
        .filter_map(|node| node.label.as_deref())
        .collect()
}

/// Presses a key while Shift is down.
fn shift(app: &mut Harness, code: Code) {
    let _ = app.runtime.handle_input(InputEvent::Key(KeyboardEvent {
        state: KeyState::Down,
        code,
        modifiers: Modifiers::SHIFT,
        ..KeyboardEvent::default()
    }));
    app.settle();
}

/// A callback that counts its calls.
fn counter() -> (Signal<u32>, impl Fn() + Clone + 'static) {
    let calls = Signal::new(0);
    let counted = calls.clone();
    (calls, move || counted.update(|calls| *calls += 1))
}

#[test]
fn text_splits_into_whole_letters() {
    assert_eq!(letters("ne\u{301}e"), ["n", "e\u{301}", "e"]);
    assert_eq!(letters("👩\u{200d}🚀!"), ["👩\u{200d}🚀", "!"]);
    assert_eq!(count("two words", Split::Letters), 8);
    assert_eq!(count("two words", Split::Words), 2);
    // Arabic letters connect, so words stay whole.
    assert!(right_to_left("مرحبا"));
    assert_eq!(count("مرحبا بك", Split::Letters), 2);
}

#[test]
fn staggered_pieces_start_in_turn() {
    let stagger = Stagger {
        each: Duration::from_millis(100),
        own: Duration::from_millis(100),
        count: 4,
    };
    assert_eq!(stagger.total(), Duration::from_millis(400));
    assert!(stagger.at(0.25, 0) > 0.99);
    assert!(stagger.at(0.25, 1) < 0.01);
    assert!(stagger.at(1.0, 3) > 0.99);
}

#[test]
fn animated_text_is_read_once_and_whole() {
    let app = show(TextEffect::new("Hello out there"));
    assert_eq!(labels(&app), ["Hello out there"]);
}

#[test]
fn scrambled_text_settles_from_the_start() {
    assert_eq!(scrambled("Hello you", "#", 0.0, 0), "##### ###");
    assert_eq!(scrambled("Hello you", "#", 0.5, 0), "Hello ###");
    assert_eq!(scrambled("Hello you", "#", 1.0, 9), "Hello you");
    assert_eq!(scrambled("Hello", "", 0.0, 0), "Hello");
    let jumble = "abcdefghijklmnop";
    assert_ne!(
        scrambled("Hello you", jumble, 0.0, 1),
        scrambled("Hello you", jumble, 0.0, 2),
    );
}

#[test]
fn a_sliding_number_is_written_as_configured() {
    let number = |value| SlidingNumber::new(value);
    assert_eq!(number(42.0).text(), "42");
    assert_eq!(number(5.0).digits(2).text(), "05");
    assert_eq!(number(-3.456).decimals(2).digits(2).text(), "-03.46");
    assert_eq!(number(-0.001).decimals(1).text(), "0.0");

    let value = Signal::new(9.0);
    let shown = value.clone();
    let mut app = live(move || SlidingNumber::new(shown.get()).into());
    assert_eq!(labels(&app), ["9"]);
    value.set(10.0);
    app.settle();
    assert_eq!(labels(&app), ["10"]);
}

fn dock(presses: impl Fn() + Clone + 'static) -> Dock {
    let item = |label: &str| {
        let icon = |_, size| SizedBox::new().width(size).height(size).into();
        DockItem::new(label, icon, presses.clone())
    };
    Dock::new("Apps", [item("Mail"), item("Notes"), item("Music")])
}

#[test]
fn a_dock_grows_under_the_pointer() {
    let (presses, press) = counter();
    let mut app = show(dock(press));
    let width = |app: &Harness, label| app.node(Role::Button, label).bounds.size.width;
    assert!((width(&app, "Mail") - 40.0).abs() < 0.1);
    app.hover_at(center(app.node(Role::Button, "Mail").bounds));
    assert!((width(&app, "Mail") - 64.0).abs() < 0.1);
    assert!((width(&app, "Notes") - 50.0).abs() < 0.1);
    assert!((width(&app, "Music") - 40.0).abs() < 0.1);
    app.click(Role::Button, "Notes");
    assert_eq!(presses.get(), 1);
    app.hover_at(Offset::new(5.0, 5.0));
    assert!((width(&app, "Mail") - 40.0).abs() < 0.1);
}

#[test]
fn a_dock_is_one_tab_stop_with_arrow_keys() {
    let (presses, press) = counter();
    let mut app = show(dock(press));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Mail"));
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("Notes"));
    app.key(Code::End);
    assert_eq!(app.focused(), Some("Music"));
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("Mail"));
    app.key(Code::Enter);
    assert_eq!(presses.get(), 1);
}

#[test]
fn an_animated_background_chooses_by_pointer_and_keyboard() {
    let selected = Signal::new(0);
    let mut app = show(AnimatedBackground::new(
        "Period",
        selected.clone(),
        ["Day", "Week", "Month"],
    ));
    app.node(Role::RadioGroup, "Period");
    app.click(Role::Radio, "Month");
    assert_eq!(selected.get(), 2);
    app.key(Code::ArrowLeft);
    assert_eq!(selected.get(), 1);
    assert_eq!(app.focused(), Some("Week"));
    assert_eq!(
        app.node(Role::Radio, "Week").state.checked,
        Some(CheckedState::Checked)
    );
}

#[test]
fn an_expandable_toolbar_opens_one_panel_at_a_time() {
    let open = Signal::new(None);
    let tool = |label: &str, text: &'static str| {
        let icon = |_| SizedBox::shrink().into();
        Tool::new(label, icon, move || Text::new(text).into())
    };
    let tools = [tool("Mail", "No mail"), tool("Files", "3 files")];
    let mut app = show(ToolbarExpandable::new("Tools", open.clone(), tools));
    app.click(Role::Button, "Mail");
    assert!(labels(&app).contains(&"No mail"));
    app.click(Role::Button, "Files");
    assert!(!labels(&app).contains(&"No mail"));
    assert_eq!(app.node(Role::Button, "Files").state.expanded, Some(true));
    app.key(Code::Escape);
    assert_eq!(open.get(), None);
    assert!(app.activate(Role::Button, "Files"));
    assert_eq!(open.get(), Some(1));
}

#[test]
fn a_transition_panel_shows_only_the_active_panel() {
    let active = Signal::new(0_usize);
    let mut app = show(TransitionPanel::new(active.clone(), |index| {
        Text::new(format!("Panel {index}")).into()
    }));
    let place = |app: &Harness, label| center(app.node(Role::Text, label).bounds).x;
    let start = place(&app, "Panel 0");
    active.set(1);
    app.advance(Duration::from_millis(16));
    app.advance(Duration::from_millis(16));
    assert!(place(&app, "Panel 1") > start, "it comes from the end");
    app.settle();
    assert_eq!(labels(&app), ["Panel 1"]);
    assert!((place(&app, "Panel 1") - start).abs() < 0.1);
}

/// Collects what a callback is given.
fn collector<T: Clone + PartialEq + 'static>() -> (Signal<Vec<T>>, impl Fn(T) + Clone + 'static) {
    let given = Signal::new(Vec::new());
    let collected = given.clone();
    (given, move |value| {
        collected.update(|values| values.push(value));
    })
}

#[test]
fn a_prompt_sends_on_enter_and_empties() {
    let text = TextEditingController::with_text("");
    let (sent, send) = collector::<String>();
    let mut app = show(PromptInput::new("Message", text.clone(), send));
    assert!(!app.node(Role::Button, "Send").state.enabled);
    app.key(Code::Tab);
    app.text("Hello");
    assert!(app.node(Role::Button, "Send").state.enabled);
    shift(&mut app, Code::Enter);
    app.text("you");
    assert_eq!(text.text(), "Hello\nyou");
    assert!(sent.get().is_empty());
    app.key(Code::Enter);
    assert_eq!(sent.get(), ["Hello\nyou"]);
    assert_eq!(text.text(), "");
    app.key(Code::Enter);
    assert_eq!(sent.get().len(), 1, "nothing to send");

    app.text("Again");
    app.click(Role::Button, "Send");
    assert_eq!(sent.get().len(), 2);
}

#[test]
fn a_prompt_can_stop_but_not_send_while_an_answer_comes() {
    let text = TextEditingController::with_text("Next");
    let (sent, send) = collector::<String>();
    let (stops, stop) = counter();
    let mut app = show(PromptInput::new("Message", text, send).on_stop(stop));
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert!(sent.get().is_empty());
    app.click(Role::Button, "Stop");
    assert_eq!(stops.get(), 1);
}

#[test]
fn suggestions_find_what_was_typed() {
    assert_eq!(find("Plan a trip", "PLAN "), Some(0..4));
    assert_eq!(find("Öffne das Über", "über"), Some(11..16));
    assert_eq!(find("Plan", ""), None);
    assert_eq!(find("Plan", "plane"), None);

    let (chosen, choose) = collector::<String>();
    let suggestion = PromptSuggestion::new("Plan a trip", move |text| choose(text.to_owned()));
    let mut app = show(suggestion.completing("plan"));
    app.click(Role::Button, "Plan a trip");
    app.key(Code::Enter);
    assert_eq!(chosen.get(), ["Plan a trip", "Plan a trip"]);
}

fn tall(lines: usize) -> Vec<Widget> {
    (0..lines)
        .map(|line| {
            let text = Text::new(format!("Line {line}"));
            SizedBox::new().height(100.0).child(text).into()
        })
        .collect()
}

#[test]
fn a_chat_stays_at_the_newest_until_the_user_looks_back() {
    const NEWEST: &str = "Scroll to the newest";
    let count = Signal::new(10);
    let shown = count.clone();
    let mut app = live(move || {
        SizedBox::new()
            .width(300.0)
            .height(300.0)
            .child(ChatContainer::new("Chat", tall(shown.get())))
            .into()
    });
    let seen = |app: &Harness, line: &str| {
        let line = app.find(Role::Text, line);
        line.is_some_and(|node| center(node.bounds).y < 390.0 && center(node.bounds).y > 90.0)
    };
    assert!(seen(&app, "Line 9"), "{}", app.dump());
    count.set(12);
    app.settle();
    assert!(seen(&app, "Line 11"));
    assert!(app.find(Role::Button, NEWEST).is_none());

    let _ = app.runtime.handle_input(InputEvent::ScrollAt {
        position: Offset::new(320.0, 240.0),
        delta: Offset::new(0.0, -400.0),
    });
    app.settle();
    assert!(!seen(&app, "Line 11"));
    app.node(Role::Button, NEWEST);
    count.set(14);
    app.settle();
    assert!(!seen(&app, "Line 13"), "it leaves the user where they are");

    app.click(Role::Button, NEWEST);
    app.settle();
    assert!(seen(&app, "Line 13"));
    assert!(app.find(Role::Button, NEWEST).is_none());
}

#[test]
fn reasoning_shows_while_it_comes_in() {
    let streaming = Signal::new(true);
    let shown = streaming.clone();
    let mut app = live(move || Reasoning::new("Because", shown.get()).into());
    let open = |app: &Harness| labels(app).contains(&"Because");
    assert!(open(&app));
    app.click(Role::Button, "Reasoning");
    assert!(!open(&app));
    app.key(Code::Enter);
    assert!(open(&app));
    streaming.set(false);
    app.settle();
    assert!(!open(&app), "it folds away when it is done");
    assert!(app.activate(Role::Button, "Reasoning"));
    assert!(open(&app));
}

#[test]
fn steps_and_thoughts_fold() {
    let open = Signal::new(true);
    let mut app = show(Column::new([
        Widget::from(Steps::new("Searching", open.clone(), ["Read a page"])),
        ChainOfThought::new([Thought::new("Compared", ["It is cheaper"])]).into(),
    ]));
    assert!(labels(&app).contains(&"Read a page"));
    app.click(Role::Button, "Searching");
    assert!(!open.get());
    assert!(!labels(&app).contains(&"Read a page"));
    let expanded = |app: &Harness| app.node(Role::Button, "Compared").state.expanded;
    assert_eq!(expanded(&app), Some(false));
    app.key(Code::Tab);
    app.key(Code::Space);
    assert_eq!(expanded(&app), Some(true));
    assert!(labels(&app).contains(&"It is cheaper"));
}

#[test]
fn a_tool_says_how_it_went_and_shows_why() {
    let open = Signal::new(false);
    let tool = UsedTool::new("send_mail", ToolState::Error, open.clone())
        .input([("to", "Ada")])
        .output("No such address");
    let mut app = show(tool);
    app.click(Role::Button, "send_mail, Error");
    assert!(open.get());
    assert!(labels(&app).contains(&"to: Ada"));
    assert!(labels(&app).contains(&"No such address"));
    app.key(Code::Enter);
    assert!(!open.get());
}

#[test]
fn a_source_opens_its_address() {
    assert_eq!(site("https://www.example.com/a?b"), "example.com");
    assert_eq!(site("http://me@example.com:80"), "example.com:80");
    assert_eq!(site("example.com"), "example.com");
    let (opened, open) = collector::<String>();
    let address = "https://example.com/a";
    let mut app = show(Source::new(address, "A page", "About it", move |address| {
        open(address.to_owned());
    }));
    app.click(Role::Link, "A page, example.com");
    app.key(Code::Enter);
    assert_eq!(opened.get(), [address, address]);
}

#[test]
fn chat_controls_report_presses() {
    let (answers, answer) = collector::<Feedback>();
    let (stops, stop) = counter();
    let (shows, show_thoughts) = counter();
    let (retries, retry) = counter();
    let mut app = show(Column::new([
        Widget::from(FeedbackBar::new("Helpful?", answer)),
        ThinkingBar::new("Thinking")
            .on_press(show_thoughts)
            .on_stop("Answer now", stop)
            .into(),
        SystemMessage::new(Notice::Error, "It failed")
            .action("Try again", retry)
            .into(),
    ]));
    for label in ["Helpful", "Not helpful", "Close"] {
        app.click(Role::Button, label);
    }
    assert_eq!(
        answers.get(),
        [Feedback::Helpful, Feedback::NotHelpful, Feedback::Dismissed]
    );
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Thinking"));
    app.key(Code::Enter);
    app.click(Role::Button, "Answer now");
    app.node(Role::Alert, "It failed");
    app.click(Role::Button, "Try again");
    assert_eq!((shows.get(), stops.get(), retries.get()), (1, 1, 1));
}

#[test]
fn files_can_be_dropped_or_chosen() {
    let (files, take) = collector::<Vec<PathBuf>>();
    let (browses, browse) = counter();
    let mut app = show(FileUpload::new(take, browse).label("Add files").hint("PDF"));
    app.click(Role::Button, "Add files, PDF");
    app.key(Code::Enter);
    assert_eq!(browses.get(), 2);

    let place = center(app.node(Role::Button, "Add files, PDF").bounds);
    let mut drag = |phase, paths: &[&str]| {
        let event = ExternalDragEvent::files(phase, paths.iter().copied(), place);
        let response = app.runtime.handle_external_drag(event);
        response.requested_operation.is_some()
    };
    assert!(drag(ExternalDragPhase::Enter, &["a.pdf", "b.pdf"]));
    let _ = drag(ExternalDragPhase::Drop, &["a.pdf", "b.pdf"]);
    assert_eq!(
        files.get(),
        [[PathBuf::from("a.pdf"), PathBuf::from("b.pdf")]]
    );
}

#[test]
fn a_response_is_read_whole_while_it_appears() {
    for appearance in [Appearance::Typewriter, Appearance::Fade] {
        let app = show(ResponseStream::new("All of it").appearance(appearance));
        assert_eq!(labels(&app), ["All of it"]);
    }
}
