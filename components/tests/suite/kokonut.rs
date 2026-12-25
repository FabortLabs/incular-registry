//! What the Kokonut UI components do.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    kokonutui::{
        activity_terrain::ActivityTerrain,
        agent_lanes::{AgentLanes, Lane, LaneStep},
        amount_pad::priced,
        bell_button::BellButton,
        branches::Branches,
        break_glass_button::BreakGlassButton,
        cart_button::CartButton,
        checkpoint::Checkpoint,
        clip_trimmer::{ClipTrimmer, clock},
        cradle_text::CradleText,
        focal_point_picker::FocalPointPicker,
        lenticular_card::LenticularCard,
        liquid_gauge::LiquidGauge,
        marking_menu::{MarkingItem, MarkingMenu},
        message_queue::MessageQueue,
        notification_stack::{Notification, NotificationStack},
        pull_cord::PullCord,
        receipt_printer::{Bought, ReceiptPrinter},
        redacted::{Part, Redacted},
        seat_map::{SeatMap, Tier},
        signature_pad::SignaturePad,
        spoiler_text::SpoilerText,
        stack_trace::{Frame, StackTrace},
        test_results::{Outcome, Suite, TestCase, TestResults},
        tip_selector::{Tip, TipSelector},
    },
    theme::Theme,
};
use std::{collections::BTreeSet, time::Duration};

fn shown(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

fn empty() -> Widget {
    SizedBox::expand().into()
}

#[test]
fn a_glass_is_filled_by_hand_and_by_key() {
    let percent = Signal::new(20);
    let mut app = shown(LiquidGauge::new("Water", percent.clone()));
    let glass = app.node(Role::Slider, "Water").bounds;
    app.click_at(center(glass));
    assert_eq!(percent.get_untracked(), 50);
    app.key(Code::PageUp);
    app.key(Code::ArrowUp);
    assert_eq!(percent.get_untracked(), 61);
    app.key(Code::End);
    app.key(Code::ArrowUp);
    assert_eq!(percent.get_untracked(), 100);
    let value = &app.node(Role::Slider, "Water").value;
    assert_eq!(value.as_deref(), Some("100%"));
}

#[test]
fn a_signature_is_drawn_undone_and_cleared() {
    let strokes = Signal::new(Vec::new());
    let mut app = shown(SignaturePad::new("Signature", strokes.clone()));
    for y in [220.0, 260.0] {
        app.drag(Offset::new(200.0, y), Offset::new(300.0, y + 20.0));
    }
    assert_eq!(strokes.get_untracked().len(), 2);
    assert!(strokes.get_untracked().iter().all(|line| line.len() > 1));
    app.click(Role::Button, "Undo");
    assert_eq!(strokes.get_untracked().len(), 1);
    app.click(Role::Button, "Clear");
    assert!(strokes.get_untracked().is_empty());
    let value = &app.node(Role::Image, "Signature").value;
    assert_eq!(value.as_deref(), Some("Not signed"));
}

#[test]
fn a_cord_switches_only_when_it_is_pulled_far() {
    let on = Signal::new(false);
    let mut app = shown(PullCord::new("Lamp", on.clone()));
    let at = center(app.node(Role::Switch, "Lamp").bounds);
    app.drag(at, Offset::new(at.x, at.y + 10.0));
    assert!(!on.get_untracked());
    app.drag(at, Offset::new(at.x, at.y + 80.0));
    assert!(on.get_untracked());
    app.click(Role::Switch, "Lamp");
    assert!(!on.get_untracked());
}

#[test]
fn seats_are_chosen_up_to_the_most() {
    let seats = Signal::new(BTreeSet::new());
    let paid = Signal::new(0);
    let pay = paid.clone();
    let tiers = [
        Tier::new("Front", 1, 500, Color::BLACK),
        Tier::new("Back", 2, 300, Color::BLACK),
    ];
    let map = SeatMap::new("Seats", seats.clone(), [2, 2], tiers)
        .taken(["2A"])
        .most(2)
        .on_continue(move |_, total| {
            pay.set(total);
        });
    let mut app = shown(map);
    for seat in ["2A", "1B", "3D", "3C"] {
        app.click(Role::Button, seat);
    }
    let chosen = BTreeSet::from(["1B".to_owned(), "3D".to_owned()]);
    assert_eq!(seats.get_untracked(), chosen);
    app.click(Role::Button, "Continue");
    assert_eq!(paid.get_untracked(), 800);
    app.click(Role::Button, "1B");
    app.click(Role::Button, "3C");
    assert_eq!(seats.get_untracked().len(), 2);
}

#[test]
fn a_receipt_is_printed_and_torn_off() {
    let bought = [Bought::new("Tea", 2, 250), Bought::new("Cake", 1, 400)];
    let mut app = shown(ReceiptPrinter::new("Shop", "Today", bought).tax(90));
    assert!(app.find(Role::Group, "Receipt of Shop").is_none());
    app.click(Role::Button, "Print");
    app.advance(Duration::from_secs(3));
    let receipt = app.node(Role::Group, "Receipt of Shop").value.clone();
    let text = "2 × Tea: $5.00, 1 × Cake: $4.00, Tax: $0.90, Total: $9.90";
    assert_eq!(receipt.as_deref(), Some(text));
    app.click(Role::Button, "Tear off");
    app.advance(Duration::from_secs(1));
    assert!(app.find(Role::Group, "Receipt of Shop").is_none());
}

#[test]
fn a_tip_is_a_share_or_an_amount() {
    assert_eq!(Tip::Percent(15).on(1010), 152);
    assert_eq!(priced(5), "0.05");
    let tip = Signal::new(None);
    let mut app = shown(TipSelector::new(2000, tip.clone(), |_| {}));
    assert!(app.find(Role::Button, "Pay $20.00").is_some());
    app.click(Role::Button, "10%");
    assert!(app.find(Role::Button, "Pay $22.00").is_some());
    app.click(Role::TextField, "Another amount");
    app.text("5");
    assert_eq!(tip.get_untracked(), Some(Tip::Amount(500)));
    assert!(app.find(Role::Button, "Pay $25.00").is_some());
    app.click(Role::Button, "20%");
    app.settle();
    assert_eq!(tip.get_untracked(), Some(Tip::Percent(20)));
}

#[test]
fn a_menu_takes_the_way_the_pointer_goes() {
    let done = Signal::new("");
    let items = ["Up", "Right", "Down", "Left"].map(|name| {
        let done = done.clone();
        let select = move || {
            done.set(name);
        };
        MarkingItem::new(name, |_| empty(), select)
    });
    let area = SizedBox::new().width(400.0).height(300.0);
    let mut app = shown(MarkingMenu::new("Letter", area, items));
    let middle = Offset::new(320.0, 240.0);
    app.drag(middle, Offset::new(420.0, 250.0));
    assert_eq!(done.get_untracked(), "Right");
    assert!(app.find(Role::Button, "Up").is_none());
    // A press alone leaves it open.
    app.click_at(middle);
    app.settle();
    app.click(Role::Button, "Down");
    assert_eq!(done.get_untracked(), "Down");
    // With the keyboard.
    app.key(Code::Enter);
    app.settle();
    app.key(Code::Enter);
    assert_eq!(done.get_untracked(), "Up");
    app.key(Code::Enter);
    app.settle();
    app.key(Code::Escape);
    app.settle();
    assert!(app.find(Role::Button, "Up").is_none());
}

#[test]
fn hidden_words_are_not_read_before_they_are_shown() {
    let shows = Signal::new(false);
    let mut app = shown(SpoilerText::new("the butler", shows.clone()));
    let read = |app: &Harness| {
        app.nodes()
            .any(|node| node.label.as_deref() == Some("the butler"))
    };
    assert!(!read(&app));
    app.click(Role::Button, "Show the hidden text");
    app.settle();
    assert!(shows.get_untracked());
    assert!(read(&app));
}

#[test]
fn a_clip_is_cut_at_both_ends() {
    let second = Duration::from_secs;
    let kept = Signal::new((second(2), second(8)));
    let clip = ClipTrimmer::new("Clip", second(10), kept.clone(), [empty()]).width(200.0);
    let mut app = shown(clip);
    let start = center(app.node(Role::Slider, "Start of Clip").bounds);
    app.drag(start, Offset::new(start.x + 40.0, start.y));
    let from = kept.get_untracked().0.as_secs_f32();
    assert!(from > 2.5 && from < 4.5, "{from}");
    app.key(Code::End);
    assert_eq!(kept.get_untracked(), (second(7), second(8)));
    app.key(Code::Tab);
    app.key(Code::PageUp);
    app.key(Code::ArrowLeft);
    assert_eq!(kept.get_untracked().1, Duration::from_millis(8900));
    assert_eq!(clock(Duration::from_millis(64_520)), "1:04.5");
}

#[test]
fn a_focal_point_is_put_by_hand_and_by_key() {
    let point = Signal::new(Offset::new(0.5, 0.5));
    let size = Size::new(200.0, 100.0);
    let mut app = shown(FocalPointPicker::new("Point", size, point.clone(), empty));
    let pin = center(app.node(Role::Slider, "Point").bounds);
    app.click_at(Offset::new(pin.x + 50.0, pin.y));
    assert!((point.get_untracked().x - 0.75).abs() < 0.01);
    app.key(Code::ArrowUp);
    app.key(Code::ArrowUp);
    assert!((point.get_untracked().y - 0.4).abs() < 0.01);
}

#[test]
fn a_pile_of_messages_spreads_out_and_gets_smaller() {
    let all = (0..3).map(|id| Notification::new(id, format!("N{id}"), "", "", |_| empty()));
    let all = Signal::new(all.collect());
    let mut app = shown(NotificationStack::new(all.clone()));
    assert!(app.find(Role::Button, "Dismiss N1").is_none());
    app.hover_at(center(app.node(Role::Button, "Dismiss N0").bounds));
    app.settle();
    app.click(Role::Button, "Dismiss N1");
    assert_eq!(all.get_untracked().len(), 2);
    app.settle();
    assert!(app.find(Role::Button, "Dismiss N1").is_none());
    assert!(app.find(Role::Button, "Dismiss N2").is_some());
}

/// Whether anything is called `label`.
fn says(app: &Harness, label: &str) -> bool {
    app.nodes().any(|node| node.label.as_deref() == Some(label))
}

#[test]
fn messages_wait_in_a_queue_that_can_be_changed() {
    let waiting = Signal::new(vec![(0, "one".to_owned()), (1, "two".to_owned())]);
    let stopped = Signal::new(false);
    let stop = stopped.clone();
    let queue = MessageQueue::new(waiting.clone(), true, move || {
        stop.set(true);
    });
    let mut app = shown(queue);
    let texts = || -> Vec<String> {
        let all = waiting.get_untracked();
        all.into_iter().map(|(_, text)| text).collect()
    };
    app.click(Role::TextField, "Message");
    app.text("three");
    app.key(Code::Enter);
    assert_eq!(texts(), ["one", "two", "three"]);
    app.click(Role::Button, "Send first: three");
    assert_eq!(texts(), ["three", "one", "two"]);
    app.click(Role::Button, "Remove one");
    app.click(Role::Button, "Edit two");
    assert_eq!(texts(), ["three"]);
    app.settle();
    app.click(Role::Button, "Send");
    assert_eq!(texts(), ["three", "two"]);
    app.click(Role::Button, "Stop");
    assert!(stopped.get_untracked());
}

#[test]
fn a_checkpoint_asks_before_it_restores() {
    let restored = Signal::new(0);
    let restore = restored.clone();
    let line = Checkpoint::new("Before", "2 messages", move || {
        restore.set(restore.get_untracked() + 1);
    });
    let mut app = shown(line);
    app.click(Role::Button, "Go back here");
    app.click(Role::Button, "Keep");
    assert_eq!(restored.get_untracked(), 0);
    app.click(Role::Button, "Go back here");
    app.click(Role::Button, "Restore");
    assert_eq!(restored.get_untracked(), 1);
    assert!(app.find(Role::Button, "Go back here").is_some());
}

#[test]
fn versions_are_stepped_through_to_the_ends() {
    let current = Signal::new(0);
    let versions = [Text::new("first"), Text::new("second")];
    let mut app = shown(Branches::new("Answers", current.clone(), versions));
    app.click(Role::Button, "Answers: previous");
    assert_eq!(current.get_untracked(), 0);
    app.click(Role::Button, "Answers: next");
    app.click(Role::Button, "Answers: next");
    assert_eq!(current.get_untracked(), 1);
    assert!(says(&app, "second") && !says(&app, "first"));
}

#[test]
fn a_secret_is_read_only_while_it_is_uncovered() {
    let parts = [Part::plain("Call"), Part::secret("phone", "555 0100")];
    let mut app = shown(Redacted::new(parts));
    assert!(says(&app, "1 covered"));
    app.click(Role::Button, "Covered phone, show it");
    assert!(says(&app, "0 covered"));
    app.click(Role::Button, "555 0100, phone, cover it");
    assert!(app.nodes().all(|node| {
        let label = node.label.as_deref().unwrap_or_default();
        !label.contains("555")
    }));
}

#[test]
fn an_error_shows_the_code_and_hides_libraries() {
    let frames = [
        Frame::new("inner", "a.rs", 5).code(["four", "five", "six"]),
        Frame::new("library", "b.rs", 1).library(),
        Frame::new("outer", "c.rs", 9).code(["nine"]),
    ];
    let mut app = shown(StackTrace::new("Error", "It broke", frames));
    assert!(says(&app, "five") && says(&app, "4"));
    assert!(app.find(Role::Button, "library").is_none());
    app.click(Role::Button, "outer");
    assert!(says(&app, "nine") && !says(&app, "five"));
    app.click(Role::Button, "Show 1 more in libraries");
    assert!(app.find(Role::Button, "library").is_some());
}

#[test]
fn test_results_are_counted_and_failures_are_open() {
    let again = Signal::new(false);
    let rerun = again.clone();
    let suites = [
        Suite::new("Good", [TestCase::new("fine", Outcome::Passed)]),
        Suite::new(
            "Bad",
            [
                TestCase::new("skips", Outcome::Skipped),
                TestCase::new("breaks", Outcome::Failed("1 is not 2".to_owned())),
            ],
        ),
    ];
    let results = TestResults::new("test", suites, move || {
        rerun.set(true);
    });
    let mut app = shown(results);
    assert!(says(&app, "1 passed, 1 failed, 1 skipped"));
    assert!(says(&app, "1 is not 2") && !says(&app, "fine"));
    app.click(Role::Button, "Run again");
    assert!(again.get_untracked());
}

#[test]
fn a_step_of_an_agent_tells_about_itself() {
    let steps = [
        LaneStep::new("Read", 0.0, 2.0),
        LaneStep::new("Write", 2.0, 5.5),
    ];
    let mut app = shown(AgentLanes::new("Task", [Lane::new("Ada", steps)]));
    assert!(says(&app, "1 agent, 5.5 s"));
    app.click(Role::Button, "Write");
    assert!(says(&app, "Ada: Write, done after 3.5 s"));
}

#[test]
fn a_bell_counts_whoever_follows() {
    let follows = Signal::new(false);
    let mut app = shown(BellButton::new("Notify me", follows.clone()).count(9));
    app.click(Role::Button, "Notify me");
    assert!(follows.get_untracked());
    app.advance(Duration::from_millis(300));
    app.click(Role::Button, "Notify me");
    assert!(!follows.get_untracked());
}

#[test]
fn a_cart_button_steps_and_goes_back_to_nothing() {
    let quantity = Signal::new(0);
    let mut app = shown(CartButton::new("tea", quantity.clone()).most(2));
    app.click(Role::Button, "Add to cart");
    app.settle();
    app.click(Role::Button, "More tea");
    app.click(Role::Button, "More tea");
    assert_eq!(quantity.get_untracked(), 2);
    app.click(Role::Button, "Less tea");
    app.click(Role::Button, "Less tea");
    app.settle();
    assert_eq!(quantity.get_untracked(), 0);
    assert!(app.find(Role::Button, "Add to cart").is_some());
}

#[test]
fn a_button_is_only_there_once_the_glass_is_broken() {
    let pressed = Signal::new(false);
    let press = pressed.clone();
    let button = BreakGlassButton::new("Stop", "All of it", "Stop now", move || {
        press.set(true);
    });
    let mut app = shown(button.blows(2));
    assert!(app.find(Role::Button, "Stop now").is_none());
    app.click(Role::Button, "Break the glass, 2 more");
    app.click(Role::Button, "Break the glass, 1 more");
    app.advance(Duration::from_secs(1));
    app.click(Role::Button, "Stop now");
    assert!(pressed.get_untracked());
    assert!(app.find(Role::Button, "Stop now").is_none());
}

#[test]
fn a_terrain_is_laid_flat_and_turned() {
    let terrain = ActivityTerrain::new("Commits", [0, 3, 5, 2]);
    let mut app = shown(terrain);
    let view = app.node(Role::Image, "Commits: 10 in 4 days").bounds;
    let from = center(view);
    app.drag(from, Offset::new(from.x + 80.0, from.y));
    app.click(Role::Button, "Map");
    app.settle();
    assert!(says(&app, "10 in all"));
}

#[test]
fn drawn_words_and_pictures_have_one_name() {
    let mut app = shown(CradleText::new("KNOCK"));
    app.advance(Duration::from_millis(400));
    assert!(says(&app, "KNOCK") && !says(&app, "K"));
    let card = LenticularCard::new("Two views", Size::new(100.0, 100.0), [empty(), empty()]);
    let mut app = shown(card);
    let at = app.node(Role::Image, "Two views").bounds.origin;
    app.hover_at(Offset::new(at.x + 5.0, at.y + 5.0));
    app.settle();
}
