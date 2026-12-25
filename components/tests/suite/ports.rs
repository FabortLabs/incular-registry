//! The behaviour of the components ported from Motion Primitives, Prompt Kit,
//! Fancy Components, Kokonut UI and Chanhdai.

use crate::support::{Harness, center};
use incular::{
    prelude::*,
    semantics::{CheckedState, Role},
};
use incular_registry_components::ui::{
    badge::Badge,
    button::Button,
    fancy::{
        elastic_line::ElasticLine,
        letter_swap::LetterSwap,
        scramble_hover::ScrambleHover,
        screensaver::bounce,
        stacking_cards::StackingCards,
        text_rotate::TextRotate,
        underline::{Underline, UnderlineMotion},
        vertical_cut_reveal::Start,
    },
    kokonutui::{
        amount_pad::{AmountPad, PadKey, cents, typed, written},
        boarding_pass::{BoardingPass, Stop},
        context_meter::{ContextMeter, ContextSegment, tokens},
        figures::grouped,
        hold_button::HoldButton,
        save_status::{SaveState, SaveStatus},
        slide_to_confirm::SlideToConfirm,
        todo::{Todo, TodoItem, TodoState},
        tool_approval::{Approval, ToolApproval},
        undo_button::UndoButton,
        uptime_card::{Day, uptime},
    },
    letters::{Split, Stagger, count, letters, right_to_left, scrambled},
    motionprimitives::{
        animated_background::AnimatedBackground,
        dock::{Dock, DockItem},
        sliding_number::SlidingNumber,
        spinning_text::SpinningText,
        spotlight::Spotlight,
        text_effect::TextEffect,
        toolbar_expandable::{Tool, ToolbarExpandable},
        transition_panel::TransitionPanel,
    },
    ncdai::{
        elastic_slider::ElasticSlider,
        icon_swap::IconSwap,
        line_nav::LineNav,
        middle_truncation::MiddleTruncation,
        pull_quote::PullQuote,
        swap_grid::shown,
        swipe_actions::{SwipeAction, SwipeActions},
        timescale::{Moment, Timescale},
        wheel_picker::WheelPicker,
    },
    promptkit::{
        chain_of_thought::{ChainOfThought, Thought},
        chat_container::ChatContainer,
        feedback_bar::{Feedback, FeedbackBar},
        file_upload::FileUpload,
        loader::{Loader, LoaderKind},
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

#[test]
fn letters_on_the_move_are_read_whole() {
    let texts = Column::new([
        Widget::from(LetterSwap::new("Roll")),
        ScrambleHover::new("Hide").into(),
        TextRotate::new(["One", "Two"]).into(),
    ]);
    let mut app = show(texts);
    assert_eq!(labels(&app), ["Roll", "Hide", "One, Two"]);
    let middle = center(app.node(Role::GenericContainer, "Hide").bounds);
    app.move_to(middle);
    app.advance(Duration::from_millis(200));
    assert_eq!(labels(&app), ["Roll", "Hide", "One, Two"]);
}

#[test]
fn a_reveal_starts_where_it_is_told() {
    let turns = |start: Start| (0..5).map(|index| start.turn(index, 5)).collect::<Vec<_>>();
    assert_eq!(turns(Start::First), [0, 1, 2, 3, 4]);
    assert_eq!(turns(Start::Last), [4, 3, 2, 1, 0]);
    assert_eq!(turns(Start::Center), [2, 1, 0, 1, 2]);
}

#[test]
fn underlines_come_and_go() {
    use UnderlineMotion::{Center, ComesInGoesOut, GoesOutComesIn, ToBackground};
    let length = |motion: UnderlineMotion, value| {
        let (start, end) = motion.line(value);
        end - start
    };
    assert!(length(Center, 0.0) < 0.01 && length(Center, 1.0) > 0.99);
    assert!(length(ComesInGoesOut, 0.0) < 0.01 && length(ComesInGoesOut, 1.0) > 0.99);
    assert!(length(ComesInGoesOut, 1.999) < 0.01);
    assert!(length(GoesOutComesIn, 0.0) > 0.99 && length(GoesOutComesIn, 0.5) < 0.01);
    assert!(length(ToBackground, 0.0) > 0.99);

    let (presses, press) = counter();
    let mut app = show(Underline::new("Read on", press));
    app.click(Role::Link, "Read on");
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert_eq!(presses.get_untracked(), 2);
}

#[test]
fn a_screensaver_turns_at_the_edges() {
    let near = |phase, place: f32| (bounce(phase) - place).abs() < 0.001;
    assert!(near(0.0, -1.0) && near(0.25, 0.0) && near(0.5, 1.0) && near(1.0, -1.0));
}

#[test]
fn stacked_cards_stop_at_their_place_on_the_pile() {
    let cards = StackingCards::new(200.0, ["One", "Two", "Three"].map(Badge::new)).peek(10.0);
    let mut app = show(SizedBox::new().width(200.0).child(cards));
    let top = |app: &Harness, label: &str| app.node(Role::Text, label).bounds.origin.y;
    let first = top(&app, "One");
    let middle = center(app.node(Role::Text, "One").bounds);
    let _ = app.runtime.handle_input(InputEvent::ScrollAt {
        position: middle,
        delta: Offset::new(0.0, 1000.0),
    });
    app.settle();
    // The pile holds still, and the last card is on top of it.
    assert!((top(&app, "One") - first).abs() < 8.0);
    assert!((top(&app, "Three") - first - 20.0).abs() < 8.0);
}

#[test]
fn an_elastic_line_comes_to_rest() {
    let mut app = show(SizedBox::new().width(200.0).child(ElasticLine::new()));
    app.move_to(Offset::new(1.0, 1.0));
    app.advance(Duration::from_secs(2));
    assert!(labels(&app).is_empty());
}

#[test]
fn a_hold_button_wants_the_whole_time() {
    let (holds, held) = counter();
    let mut app = show(HoldButton::new("Delete", held).done("Deleted"));
    let middle = center(app.node(Role::Button, "Delete").bounds);
    app.click_at(middle);
    app.advance(Duration::from_secs(3));
    assert_eq!(holds.get_untracked(), 0, "a click is not enough");

    app.press_at(middle);
    for _ in 0..90 {
        app.advance(Duration::from_millis(16));
    }
    assert_eq!(holds.get_untracked(), 1);
    app.node(Role::Button, "Deleted");
    app.release_at(middle);
    for _ in 0..4 {
        app.settle();
    }
    app.node(Role::Button, "Delete");
    assert_eq!(holds.get_untracked(), 1);
}

#[test]
fn a_hold_button_starts_and_stops_by_key() {
    let (holds, held) = counter();
    let mut app = show(HoldButton::new("Delete", held));
    app.key(Code::Tab);
    app.key(Code::Enter);
    app.key(Code::Enter);
    app.settle();
    app.settle();
    app.settle();
    assert_eq!(holds.get_untracked(), 0, "the second press stops it");
    app.key(Code::Enter);
    app.settle();
    app.settle();
    app.settle();
    assert_eq!(holds.get_untracked(), 1);
}

#[test]
fn an_undo_button_acts_only_when_the_time_is_up() {
    let (commits, commit) = counter();
    let button = UndoButton::new("Archive", commit).duration(Duration::from_millis(1500));
    let mut app = show(button);
    app.click(Role::Button, "Archive");
    app.click(Role::Button, "Undo");
    for _ in 0..4 {
        app.settle();
    }
    assert_eq!(commits.get_untracked(), 0);
    app.click(Role::Button, "Archive");
    for _ in 0..3 {
        app.settle();
    }
    assert_eq!(commits.get_untracked(), 1);
}

#[test]
fn sliding_to_confirm_goes_all_the_way() {
    let (confirms, confirm) = counter();
    let slider = SlideToConfirm::new("Pay", confirm).done("Paid");
    let mut app = show(SizedBox::new().width(300.0).height(48.0).child(slider));
    let knob = center(app.node(Role::Button, "Pay").bounds);
    app.drag(knob, Offset::new(knob.x + 120.0, knob.y));
    assert_eq!(confirms.get_untracked(), 0);
    let back = center(app.node(Role::Button, "Pay").bounds);
    assert!((back.x - knob.x).abs() < 1.0, "it slides back");
    app.drag(knob, Offset::new(knob.x + 260.0, knob.y));
    assert_eq!(confirms.get_untracked(), 1);
    app.node(Role::Button, "Paid");
}

#[test]
fn sliding_to_confirm_works_by_key_but_not_by_one_press() {
    let (confirms, confirm) = counter();
    let slider = SlideToConfirm::new("Pay", confirm);
    let mut app = show(SizedBox::new().width(300.0).height(48.0).child(slider));
    app.key(Code::Tab);
    app.key(Code::Enter);
    app.key(Code::ArrowRight);
    assert_eq!(confirms.get_untracked(), 0);
    app.key(Code::End);
    assert_eq!(confirms.get_untracked(), 1);
}

#[test]
fn large_numbers_get_commas() {
    assert_eq!(grouped(1_234_567.8, 2), "1,234,567.80");
    assert_eq!(grouped(-1_000.0, 0), "-1,000");
    assert_eq!(grouped(-100.0, 0), "-100");
    assert_eq!(grouped(999.0, 0), "999");
}

#[test]
fn typed_amounts_stay_amounts() {
    const DOT: PadKey = PadKey::Point;
    let write = |keys: &[PadKey]| {
        let mut text = String::new();
        for key in keys {
            text = typed(&text, *key, 100_000);
        }
        text
    };
    let digit = PadKey::Digit;
    assert_eq!(write(&[digit(1), digit(2), DOT, digit(5)]), "12.5");
    assert_eq!(write(&[DOT, DOT, digit(5)]), "0.5");
    assert_eq!(
        write(&[digit(1), DOT, digit(2), digit(3), digit(4)]),
        "1.23"
    );
    assert_eq!(write(&[digit(0), digit(0), digit(7)]), "7");
    assert_eq!(write(&[digit(9), digit(9), digit(9), digit(9)]), "999");
    assert_eq!(write(&[digit(4), PadKey::Delete, PadKey::Delete]), "");
    assert_eq!(cents("12.5"), Some(1_250));
    assert_eq!(cents("1.234"), None);
    assert_eq!(written(1_205), "12.05");
}

#[test]
fn an_amount_pad_takes_presses_and_keys() {
    let (amount, sent) = (Signal::new(0), Signal::new(0));
    let send = sent.clone();
    let on_send = move |cents| {
        send.set(cents);
    };
    let pad = AmountPad::new(amount.clone(), on_send).presets([2_500]);
    let mut app = show(SizedBox::new().width(280.0).child(pad));
    app.click(Role::Button, "4");
    app.click(Role::Button, "2");
    assert_eq!(amount.get_untracked(), 4_200);
    app.character(Code::Digit7, "7");
    assert_eq!(amount.get_untracked(), 42_700);
    app.key(Code::Backspace);
    assert_eq!(amount.get_untracked(), 4_200);
    app.click(Role::Button, "$25");
    assert_eq!(amount.get_untracked(), 2_500);
    app.click(Role::Button, "Send");
    assert_eq!(sent.get_untracked(), 2_500);
}

#[test]
fn a_context_meter_says_how_full_it_is() {
    assert_eq!(tokens(950), "950");
    assert_eq!(tokens(14_200), "14.2k");
    assert_eq!(tokens(200_000), "200k");
    assert_eq!(tokens(1_500_000), "1.5M");
    let parts = [
        ContextSegment::new("Files", 40_000),
        ContextSegment::new("Tools", 10_000),
    ];
    let app = show(ContextMeter::new(200_000, parts));
    let meter = app.node(Role::Meter, "Context");
    assert_eq!(meter.value.as_deref(), Some("25%, 50k of 200k tokens"));
}

#[test]
fn a_tool_is_approved_once_always_or_not() {
    let answers = Signal::new(Vec::new());
    let given = answers.clone();
    let ask = ToolApproval::new("terminal", "Run it?", "ls", move |answer| {
        given.update(|answers| answers.push(answer));
    });
    let mut app = show(SizedBox::new().width(400.0).child(ask));
    app.click(Role::Button, "Allow");
    app.click(Role::Checkbox, "Always allow");
    app.click(Role::Button, "Allow");
    app.key(Code::Escape);
    let expected = [Approval::Once, Approval::Always, Approval::Denied];
    assert_eq!(answers.get_untracked(), expected);
}

#[test]
fn plans_and_saving_are_announced() {
    let plan = Todo::new(
        "Plan",
        [
            TodoItem::new("Look", TodoState::Completed),
            TodoItem::new("Book", TodoState::InProgress).doing("Booking"),
        ],
    );
    let app = show(SizedBox::new().width(300.0).child(plan));
    app.node(Role::ListItem, "Look, done");
    app.node(Role::ListItem, "Booking, in progress");
    app.node(Role::Status, "1 of 2 done");

    let (retries, retry) = counter();
    let mut app = show(SaveStatus::new(SaveState::Failed).on_retry(retry));
    app.node(Role::Status, "Could not save");
    app.click(Role::Button, "Try again");
    assert_eq!(retries.get_untracked(), 1);
}

#[test]
fn uptime_leaves_out_unknown_days() {
    assert_eq!(uptime(&[Day::Unknown]), None);
    let half_down = [Day::Up, Day::Down(1440, String::new()), Day::Unknown];
    assert!(uptime(&half_down).is_some_and(|share| (share - 50.0).abs() < 0.001));
}

#[test]
fn a_changed_gate_says_what_it_was() {
    let stop = |code: &str| Stop::new(code, "Town", "10:00");
    let pass =
        BoardingPass::new("NW 1", stop("LIS"), stop("VIE"), "Mara").changed("Gate", "B1", "C4");
    let app = show(SizedBox::new().width(380.0).child(pass));
    assert!(labels(&app).contains(&"C4, was B1"), "{}", app.dump());
}

#[test]
fn an_elastic_slider_moves_by_steps() {
    let value = Signal::new(1.0);
    let slider = ElasticSlider::new("Scale", value.clone()).scale(0.0, 2.0, 0.1);
    assert!((slider.snap(0.34) - 0.3).abs() < 1e-6);
    assert!((slider.snap(9.0) - 2.0).abs() < 1e-6);
    let mut app = show(SizedBox::new().width(200.0).height(40.0).child(slider));
    let near = |expected: f32| (value.get_untracked() - expected).abs() < 1e-6;
    app.key(Code::Tab);
    app.key(Code::ArrowRight);
    assert!(near(1.1));
    app.key(Code::End);
    assert!(near(2.0));
    let bounds = app.node(Role::Slider, "Scale").bounds;
    let middle = center(bounds);
    app.drag(middle, Offset::new(bounds.origin.x - 80.0, middle.y));
    assert!(near(0.0));
    app.click_at(middle);
    assert!(near(1.0));
}

#[test]
fn an_elastic_slider_stretches_less_and_less() {
    let pull = |part| ElasticSlider::stretch(part, 100.0);
    assert!(pull(0.4).abs() < 1e-6 && pull(1.0).abs() < 1e-6);
    assert!(pull(-0.5) < 0.0);
    assert!(pull(1.5) > 0.0 && pull(9.0) > pull(1.5) && pull(9.0) < 12.0);
}

#[test]
fn a_wheel_picker_turns_by_every_means() {
    let chosen = Signal::new(3);
    let options = (0..10).map(|index| index.to_string());
    let picker = WheelPicker::new("Hour", options, chosen.clone());
    let mut app = show(SizedBox::new().width(100.0).height(180.0).child(picker));
    let middle = center(app.node(Role::Slider, "Hour").bounds);
    assert_eq!(app.node(Role::Slider, "Hour").value.as_deref(), Some("3"));
    app.click_at(Offset::new(middle.x, middle.y + 36.0));
    assert_eq!(chosen.get_untracked(), 4);
    app.key(Code::ArrowUp);
    app.key(Code::ArrowUp);
    assert_eq!(chosen.get_untracked(), 2);
    app.drag(middle, Offset::new(middle.x, middle.y - 80.0));
    assert!(chosen.get_untracked() > 2);
    app.key(Code::End);
    let _ = app.runtime.handle_input(InputEvent::ScrollAt {
        position: middle,
        delta: Offset::new(0.0, -50.0),
    });
    app.settle();
    assert_eq!(chosen.get_untracked(), 8);
}

#[test]
fn a_swiped_row_shows_its_actions() {
    let (deletes, delete) = counter();
    let icon = |_| SizedBox::shrink().into();
    let row = SwipeActions::new(
        50.0,
        Badge::new("Mail"),
        [SwipeAction::new("Delete", icon, delete)],
    );
    let mut app = show(SizedBox::new().width(300.0).height(50.0).child(row));
    let action = center(app.node(Role::Button, "Delete").bounds);
    app.click_at(action);
    assert_eq!(deletes.get_untracked(), 0, "the row covers it");
    app.drag(action, Offset::new(action.x - 90.0, action.y));
    app.click_at(action);
    assert_eq!(deletes.get_untracked(), 1);
    app.click_at(action);
    assert_eq!(deletes.get_untracked(), 1, "the row is back");
}

#[test]
fn a_row_opens_for_the_keyboard() {
    let (deletes, delete) = counter();
    let icon = |_| SizedBox::shrink().into();
    let row = SwipeActions::new(
        50.0,
        Badge::new("Mail"),
        [SwipeAction::new("Delete", icon, delete)],
    );
    let mut app = show(SizedBox::new().width(300.0).height(50.0).child(row));
    let place = |app: &Harness| {
        let bounds = app.node(Role::Text, "Mail").bounds;
        bounds.origin.x + bounds.size.width
    };
    let rest = place(&app);
    app.key(Code::Tab);
    app.settle();
    assert!(place(&app) < rest - 70.0, "{}", app.dump());
    app.key(Code::Enter);
    app.settle();
    assert_eq!(deletes.get_untracked(), 1);
    assert!((place(&app) - rest).abs() < 1.0);
}

#[test]
fn a_swap_grid_never_shows_a_thing_twice() {
    for (places, count) in [(4, 7), (3, 4), (2, 5)] {
        for turn in 0..places * count {
            let mut row: Vec<_> = (0..places)
                .map(|place| shown(place, turn, places, count))
                .collect();
            row.sort_unstable();
            row.dedup();
            assert_eq!(row.len(), places, "{places} of {count}, turn {turn}");
        }
    }
}

#[test]
fn a_name_cut_in_the_middle_is_read_whole() {
    let name = MiddleTruncation::new("a-very-long-report-name-final.pdf").end(9);
    assert_eq!(
        name.split(),
        ("a-very-long-report-name-".into(), "final.pdf".into())
    );
    let app = show(SizedBox::new().width(120.0).child(name));
    assert_eq!(labels(&app), ["a-very-long-report-name-final.pdf"]);
}

#[test]
fn a_line_nav_goes_to_the_pressed_link() {
    let current = Signal::new(0);
    let chosen = current.clone();
    let mut app = live(move || LineNav::new("Page", ["One", "Two"], chosen.clone()).into());
    app.click(Role::Link, "Two");
    assert_eq!(current.get_untracked(), 1);
    assert!(app.node(Role::Link, "Two").state.selected);
}

#[test]
fn a_timescale_starts_at_the_latest() {
    let moments = (0..9).map(|year| Moment::new(format!("{year}"), "Title", "Text"));
    let app = show(
        SizedBox::new()
            .width(300.0)
            .child(Timescale::new("Years", moments)),
    );
    let place = |label| app.node(Role::Text, label).bounds.origin.x;
    let area = app.node(Role::List, "Years").bounds.origin.x;
    assert!(place("8") > area, "{}", app.dump());
    assert!(place("0") < area, "{}", app.dump());
}

#[test]
fn swapped_icons_and_quotes_show() {
    let state = Signal::new(0);
    let now = state.clone();
    let mut app = live(move || {
        let index = now.get();
        IconSwap::new(index, Badge::new(["Copy", "Copied"][index])).into()
    });
    state.set(1);
    app.settle();
    assert_eq!(labels(&app), ["Copied"]);
    let app = show(PullQuote::new("Good.", "Ines", "Printer").marks("«", "»"));
    assert_eq!(labels(&app), ["«Good.»", "Ines", "Printer"]);
}

#[test]
fn spinning_text_and_loaders_say_one_thing() {
    use LoaderKind::{Bars, Classic, Dots, Pulse, Terminal, Text, TextDots, Typing, Wave};
    let app = show(SpinningText::new("round and round · "));
    assert_eq!(labels(&app).len(), 1, "{}", app.dump());
    for kind in [
        Classic, Pulse, Dots, Typing, Wave, Bars, Terminal, Text, TextDots,
    ] {
        let mut app = show(Loader::new(kind, "Loading"));
        for _ in 0..3 {
            assert_eq!(labels(&app), ["Loading"], "{kind:?}");
            app.advance(Duration::from_millis(300));
        }
    }
}

#[test]
fn a_spotlight_leaves_its_content_usable() {
    let (presses, press) = counter();
    let mut app = show(Spotlight::new(Button::new("Open").on_press(press)));
    app.click(Role::Button, "Open");
    app.move_to(Offset::new(1.0, 1.0));
    app.settle();
    app.click(Role::Button, "Open");
    assert_eq!(presses.get_untracked(), 2);
}
