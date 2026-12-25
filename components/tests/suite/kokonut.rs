//! What the Kokonut UI components do.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    calendar::DateRange,
    date::Date,
    kokonutui::{
        activity_terrain::ActivityTerrain,
        agent_lanes::{AgentLanes, Lane, LaneStep},
        aligned_translation::{AlignedTranslation, Translation},
        amount_pad::priced,
        balloon_text::BalloonText,
        bell_button::BellButton,
        branches::Branches,
        break_glass_button::BreakGlassButton,
        card_field::{CardField, brand, checks},
        cart_button::CartButton,
        checkpoint::Checkpoint,
        clip_trimmer::{ClipTrimmer, clock},
        code_run::{CodeRun, RunState},
        connect_app::{ConnectApp, ConnectState, Permission},
        contact_sheet::ContactSheet,
        cradle_text::CradleText,
        currency_transfer::{Account, CurrencyTransfer},
        focal_point_picker::FocalPointPicker,
        handoff::{Handoff, HandoffState, place},
        inline_edit::{EditPart, InlineEdit, settled},
        lenticular_card::LenticularCard,
        liquid_gauge::LiquidGauge,
        location_picker::{LocationPicker, Town},
        marking_menu::{MarkingItem, MarkingMenu},
        memory::{Fact, MemoryList},
        message_queue::MessageQueue,
        metric_card::MetricCard,
        model_selector::{Choice, Effort, Model, ModelSelector},
        morphic_navbar::MorphicNavbar,
        notification_stack::{Notification, NotificationStack},
        order_status::OrderStatus,
        page_flip::PageFlip,
        patch_cable::PatchCable,
        photo_straighten::{PhotoStraighten, cover},
        plucked_text::PluckedText,
        pull_cord::PullCord,
        receipt_printer::{Bought, ReceiptPrinter},
        redacted::{Part, Redacted},
        scroll_index::{IndexPart, ScrollIndex},
        seat_map::{SeatMap, Tier},
        signature_pad::SignaturePad,
        slot_picker::{Slot, SlotDay, SlotPicker},
        spending_ring::SpendingRing,
        spoiler_text::SpoilerText,
        stack_trace::{Frame, StackTrace},
        status_island::{IslandTask, StatusIsland, TaskState},
        stay_picker::{StayPicker, nights},
        synced_transcript::{Said, SyncedTranscript},
        team_selector::TeamSelector,
        tear_button::TearButton,
        test_results::{Outcome, Suite, TestCase, TestResults},
        timezone_planner::{Person, TimezonePlanner, best},
        tip_selector::{Tip, TipSelector},
        token_alternatives::{Token, TokenAlternatives},
        tool_calls::{CallState, ToolCall, ToolCalls},
        vision::{Found, Vision},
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

#[test]
fn a_team_has_from_one_to_the_most_seats() {
    let seats = Signal::new(2);
    let mut app = shown(TeamSelector::new("Team", seats.clone(), ["Ann Lee"]).most(3));
    app.click(Role::Button, "More seats");
    app.click(Role::Button, "More seats");
    assert_eq!(seats.get_untracked(), 3);
    for _ in 0..4 {
        app.click(Role::Button, "Fewer seats");
    }
    assert_eq!(seats.get_untracked(), 1);
    assert!(says(&app, "1 person"));
}

#[test]
fn a_part_of_the_ring_is_read_in_the_middle() {
    let mut app = shown(SpendingRing::new("All", [("Rent", 75_00), ("Food", 25_00)]));
    app.settle();
    assert!(says(&app, "$100.00"));
    app.click(Role::Button, "Food");
    let read = |app: &Harness| {
        let texts = app.nodes().filter(|node| node.role == Role::Text);
        texts
            .filter_map(|node| node.label.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(read(&app), ["Food", "$25.00"]);
    // The first part is on the right side of the ring.
    let words = app.node(Role::Text, "$25.00").bounds;
    app.hover_at(Offset::new(center(words).x + 82.0, center(words).y));
    app.settle();
    assert_eq!(read(&app), ["Rent", "$75.00"]);
}

#[test]
fn a_photo_is_turned_and_always_covers_its_frame() {
    let degrees = Signal::new(0.0);
    let size = Size::new(200.0, 100.0);
    let mut app = shown(PhotoStraighten::new(empty(), size, degrees.clone()));
    let scale = center(app.node(Role::Slider, "Angle").bounds);
    app.drag(scale, Offset::new(scale.x - 45.0, scale.y));
    assert!(degrees.get_untracked() > 2.0);
    app.click(Role::Button, "Level");
    assert!(degrees.get_untracked().abs() < f32::EPSILON);
    assert!((cover(size, 0.0) - 1.0).abs() < 0.001);
    assert!((cover(size, 90.0) - 2.0).abs() < 0.001);
}

#[test]
fn cables_are_plugged_in_by_press_and_by_drag() {
    let cables = Signal::new([(0, 0)].into());
    let board = PatchCable::new(["A", "B"], ["X", "Y"], cables.clone());
    let mut app = shown(board);
    app.click(Role::Button, "B");
    app.click(Role::Button, "Y");
    assert_eq!(cables.get_untracked(), [(0, 0), (1, 1)].into());
    // A target takes one cable, so B loses its own.
    let from = center(app.node(Role::Button, "A").bounds);
    let to = center(app.node(Role::Button, "Y").bounds);
    app.drag(from, to);
    assert_eq!(cables.get_untracked(), [(0, 1)].into());
    app.click(Role::Button, "A");
    assert!(cables.get_untracked().is_empty());
}

#[test]
fn a_book_is_turned_page_by_page() {
    let open = Signal::new(0);
    let pages = ["one", "two", "three", "four"].map(Text::new);
    let book = PageFlip::new("Book", Size::new(100.0, 120.0), open.clone(), pages);
    let mut app = shown(book);
    assert!(says(&app, "one") && !says(&app, "three"));
    app.click(Role::Button, "Page on");
    app.settle();
    app.settle();
    assert_eq!(open.get_untracked(), 1);
    assert!(says(&app, "four") && !says(&app, "one"));
    app.click_at(center(app.node(Role::Text, "three").bounds));
    assert_eq!(open.get_untracked(), 0);
}

#[test]
fn frames_are_picked_from_a_sheet() {
    let picked = Signal::new(BTreeSet::new());
    let used = Signal::new(0);
    let done = used.clone();
    let frames = (1..=5).map(|index| (format!("F{index}"), empty()));
    let sheet = ContactSheet::new("Roll", frames, picked.clone(), move |picked| {
        done.set(picked.len());
    });
    let mut app = shown(sheet);
    for frame in ["F1", "F5", "F2", "F1"] {
        app.click(Role::Button, frame);
    }
    assert_eq!(picked.get_untracked(), BTreeSet::from([1, 4]));
    app.click(Role::Button, "Use them");
    assert_eq!(used.get_untracked(), 2);
}

#[test]
fn tool_calls_unfold_to_their_results() {
    let calls = [
        ToolCall::new("Search", "tides", "2 pages"),
        ToolCall::new("Read", "a page", "Too slow").state(CallState::Failed),
    ];
    let mut app = shown(ToolCalls::new(calls));
    app.click(Role::Button, "Used 2 tools, 1 failed");
    app.settle();
    app.click(Role::Button, "Read");
    app.settle();
    assert!(says(&app, "Too slow") && !says(&app, "2 pages"));
}

#[test]
fn an_order_says_how_far_it_is() {
    let app = shown(OrderStatus::new("Shop", "Home", 0.5, 1));
    let map = app.node(Role::ProgressBar, "From Shop to Home");
    assert_eq!(map.value.as_deref(), Some("50%"));
    assert!(says(&app, "1 minute"));
    let app = shown(OrderStatus::new("Shop", "Home", 1.0, 0));
    assert!(says(&app, "It is there"));
}

#[test]
fn a_time_is_booked_where_the_length_fits() {
    let day = SlotDay::new("Mon", "1", [(540, 660)]);
    assert_eq!(day.starts(60), [540, 570, 600]);
    let booked = Signal::new(None);
    let book = booked.clone();
    let picker = SlotPicker::new([day, SlotDay::new("Tue", "2", [])], move |slot| {
        book.set(Some(slot));
    });
    let mut app = shown(picker);
    app.click(Role::Button, "10:30");
    app.click(Role::Button, "60 min");
    // An hour from 10:30 does not fit any more.
    assert!(app.find(Role::Button, "Choose a time").is_some());
    app.click(Role::Button, "9:30");
    app.click(Role::Button, "Book 9:30 to 10:30");
    let slot = Slot {
        day: 0,
        start: 570,
        minutes: 60,
    };
    assert_eq!(booked.get_untracked(), Some(slot));
}

#[test]
fn a_transcript_follows_and_moves_the_recording() {
    let second = Duration::from_secs;
    let said = || Said::new("Ann", "one two three", second(2), second(5));
    assert_eq!(said().words_by(second(1)), 0);
    assert_eq!(said().words_by(second(2)), 1);
    assert_eq!(said().words_by(second(5)), 3);
    let (time, playing) = (Signal::new(second(0)), Signal::new(false));
    let mut app = shown(SyncedTranscript::new(
        [said()],
        time.clone(),
        playing.clone(),
    ));
    app.click(Role::Button, "Ann: one two three");
    assert_eq!(time.get_untracked(), second(2));
    app.click(Role::Button, "Play");
    assert!(playing.get_untracked());
    assert!(app.find(Role::Button, "Pause").is_some());
}

#[test]
fn a_meeting_is_put_where_nobody_sleeps() {
    let people = [Person::new("A", "", 0), Person::new("B", "", 330)];
    assert_eq!(people[1].clock(20 * 60), 90);
    // From 9:00 in A until 17:00 in B, which is 11:30 in A.
    assert_eq!(best(&people, 60), 9 * 60);
    let start = Signal::new(0);
    let mut app = shown(TimezonePlanner::new(people, start.clone()));
    assert!(says(&app, "2 people sleep then"));
    app.click(Role::Button, "Best time");
    assert_eq!(start.get_untracked(), 540);
    app.click(Role::Slider, "Start of the meeting");
    app.key(Code::ArrowRight);
    assert_eq!(start.get_untracked(), 570);
    assert!(says(&app, "Everyone is awake"));
}

#[test]
fn an_uncertain_word_is_changed_for_another() {
    let picked = Signal::new(Vec::new());
    let told = Signal::new(None);
    let tell = told.clone();
    let tokens = [
        Token::text("It was"),
        Token::choice([("red", 60), ("blue", 40)]),
    ];
    let answer = TokenAlternatives::new(tokens, picked.clone(), move |token, word| {
        tell.set(Some((token, word)));
    });
    let mut app = shown(answer);
    app.click(Role::Button, "red");
    app.settle();
    app.click(Role::ListItem, "blue, 40%");
    app.settle();
    assert_eq!(told.get_untracked(), Some((1, 1)));
    assert_eq!(picked.get_untracked(), [0, 1]);
    assert!(app.find(Role::Button, "blue").is_some());
}

#[test]
fn a_plucked_string_comes_to_rest() {
    let mut app = shown(PluckedText::new("AB"));
    app.drag(Offset::new(320.0, 240.0), Offset::new(320.0, 280.0));
    app.advance(Duration::from_secs(3));
    assert!(says(&app, "AB"));
}

#[test]
fn an_island_shows_what_failed_first() {
    let tasks = [
        IslandTask::new("Copy", TaskState::Running(Some(40))),
        IslandTask::new("Send", TaskState::Failed),
    ];
    let mut app = shown(StatusIsland::new(tasks));
    let island = app.node(Role::Button, "1 task is running");
    let about = island.description.as_deref();
    assert_eq!(about, Some("Copy: 40%, Send: failed"));
    app.click(Role::Button, "1 task is running");
    app.settle();
    let island = app.node(Role::Button, "1 task is running").bounds;
    assert!(island.size.height > 80.0);
}

#[test]
fn a_card_is_checked_before_it_is_charged() {
    assert!(checks("4242424242424242") && !checks("4242424242424241"));
    assert!(!checks("4242"));
    assert_eq!(brand("5555"), Some("Mastercard"));
    assert_eq!(brand("2221"), Some("Mastercard"));
    assert_eq!(brand("37"), Some("Amex"));
    assert_eq!(brand(""), None);
    let paid = Signal::new(None);
    let pay = paid.clone();
    let mut app = shown(CardField::new("Pay", move |card| {
        pay.set(Some(card));
    }));
    app.click(Role::Button, "Pay");
    assert!(paid.get_untracked().is_none());
    let number = app.node(Role::TextField, "Card number");
    assert_eq!(number.description.as_deref(), Some("Check the number"));
    for (field, text) in [
        ("Card number", "4242424242424242"),
        ("Expiry", "0431"),
        ("Security code", "123"),
    ] {
        app.click(Role::TextField, field);
        app.text(text);
    }
    app.click(Role::Button, "Pay");
    let card = paid.get_untracked().expect("the card is good");
    assert_eq!((card.month, card.year), (4, 31));
    assert_eq!(format!("{card:?}"), "CardDetails");
}

#[test]
fn a_metric_is_compared_with_the_days_before() {
    let days = [10.0, 10.0, 15.0, 15.0].map(|value| ("day", value));
    let card = MetricCard::new("Visits", days).periods([2, 1]);
    let mut app = shown(card);
    assert!(says(&app, "30") && says(&app, "+50.0% on the days before"));
    app.click(Role::Button, "1 days");
    assert!(says(&app, "15") && says(&app, "+0.0% on the days before"));
}

#[test]
fn a_ticket_is_torn_all_the_way_or_not_at_all() {
    let torn = Signal::new(false);
    let count = Signal::new(0);
    let tell = count.clone();
    let ticket = TearButton::new("Delete", torn.clone(), move || {
        tell.update(|count| *count += 1);
    });
    let mut app = shown(ticket.done("Deleted"));
    let stub = center(
        app.node(Role::Button, "Delete: Tear off the stub to confirm")
            .bounds,
    );
    app.drag(stub, stub + Offset::new(30.0, 0.0));
    app.settle();
    assert!(!torn.get_untracked());
    app.drag(stub, stub + Offset::new(90.0, 20.0));
    app.settle();
    assert!(torn.get_untracked() && count.get_untracked() == 1);
    assert!(says(&app, "Deleted"));
}

#[test]
fn a_balloon_is_popped_and_blown_up() {
    let mut app = shown(BalloonText::new("A B"));
    app.click(Role::Button, "Pop B");
    app.advance(Duration::from_secs(1));
    assert!(app.find(Role::Button, "Pop A").is_some());
    app.click(Role::Button, "Blow up B");
    assert!(app.find(Role::Button, "Pop B").is_some());
}

#[test]
fn ticks_lead_to_their_headings() {
    let parts = ["One", "Two", "Three"].map(|title| IndexPart::new(title, 200.0, empty()));
    let index = SizedBox::new()
        .width(300.0)
        .height(250.0)
        .child(ScrollIndex::new(parts));
    let mut app = shown(index);
    let read = |app: &Harness, title| app.node(Role::Button, title).state.selected;
    assert!(read(&app, "One"));
    app.click(Role::Button, "Two");
    app.advance(Duration::from_secs(1));
    assert!(read(&app, "Two") && !read(&app, "One"));
}

#[test]
fn another_model_keeps_the_effort_it_has() {
    let effort = |label| Effort::new(label, format!("{label} hint"));
    let models = [
        Model::new("Large", "", [effort("Low"), effort("High")]),
        Model::new("Small", "", [effort("Least"), effort("Low")]),
    ];
    let choice = Signal::new(Choice::default());
    let mut app = shown(ModelSelector::new(models, choice.clone()));
    app.click(Role::Radio, "Small");
    let at = |model, effort| Choice { model, effort };
    assert_eq!(choice.get_untracked(), at(1, 1));
    app.click(Role::Radio, "Least");
    app.click(Role::Radio, "Large");
    assert_eq!(choice.get_untracked(), at(0, 0));
    app.click(Role::Radio, "High");
    assert!(says(&app, "High hint"));
}

#[test]
fn a_chat_is_handed_over_to_who_joined() {
    let places = [1, 2, 3, 4, 11, 21, 112].map(place);
    let said = ["Next", "2nd", "3rd", "4th", "11th", "21st", "112th"];
    assert_eq!(places, said.map(|place| format!("{place} in line")));
    let stays = Signal::new(false);
    let stay = stays.clone();
    let handoff = |state| Handoff::new("Team", ["Ann Lee"], state).shared(["A fact"]);
    let waiting = handoff(HandoffState::Waiting(2)).on_stay(move || {
        stay.set(true);
    });
    let mut app = shown(waiting);
    assert!(says(&app, "They will know"));
    app.click(Role::Button, "Stay with the assistant");
    assert!(stays.get_untracked());
    let app = shown(handoff(HandoffState::Joined("Ann Lee".to_owned())));
    assert!(says(&app, "They know"));
}

#[test]
fn facts_are_changed_forgotten_and_brought_back() {
    let start = vec![Fact::new("Food", "Likes figs"), Fact::new("Work", "Paints")];
    let facts = Signal::new(start.clone());
    let mut app = shown(MemoryList::new(facts.clone()));
    app.click(Role::Button, "Forget Likes figs");
    assert_eq!(facts.get_untracked(), start[1..]);
    app.click(Role::Button, "Undo");
    assert_eq!(facts.get_untracked(), start);
    app.click(Role::Button, "Change Paints");
    app.click(Role::TextField, "Change Paints");
    app.select_all();
    app.text("Draws");
    app.click(Role::Button, "Save");
    assert_eq!(facts.get_untracked()[1].text, "Draws");
}

#[test]
fn what_was_found_is_shown_by_its_name() {
    let found = [Found::new("Cat", [0.1, 0.1, 0.5, 0.5], 90)];
    let mut app = shown(Vision::new(empty(), Size::new(200.0, 100.0), found));
    assert!(says(&app, "1 thing, 90% certain"));
    app.click(Role::Button, "Cat");
    let cat = app.node(Role::Button, "Cat");
    assert_eq!(cat.state.toggled, Some(true));
}

#[test]
fn words_know_their_translation() {
    let german = Translation::new("German", [("Haus", 1), ("rotes", 0)]);
    let french = Translation::new("French", [("maison", 1), ("rouge", 0)]);
    let mut app = shown(AlignedTranslation::new(["red", "house"], [german, french]));
    let other = |app: &Harness, part: &str| app.node(Role::Button, part).description.clone();
    assert_eq!(other(&app, "house").as_deref(), Some("Haus"));
    app.click(Role::Button, "French");
    assert_eq!(other(&app, "house").as_deref(), Some("maison"));
    assert_eq!(other(&app, "rouge").as_deref(), Some("red"));
}

#[test]
fn an_app_is_connected_with_what_was_allowed() {
    let (write, asked) = (Signal::new(false), Signal::new(false));
    let card = |state| {
        let permissions = [
            Permission::needed("Read"),
            Permission::optional("Write", write.clone()),
        ];
        let ask = asked.clone();
        let card = ConnectApp::new("Notes", empty(), permissions, move || {
            ask.set(true);
        });
        shown(card.state(state))
    };
    let app = card(ConnectState::Connected);
    assert!(says(&app, "Read") && app.find(Role::Switch, "Write").is_none());
    let mut app = card(ConnectState::Asking);
    app.click(Role::Switch, "Write");
    app.click(Role::Button, "Connect");
    assert!(write.get_untracked() && asked.get_untracked());
}

#[test]
fn each_change_is_kept_or_taken_back() {
    let start = vec![
        EditPart::same("It"),
        EditPart::change("is", "was"),
        EditPart::change("very", ""),
        EditPart::same("cold"),
    ];
    assert_eq!(settled(&start, true), "It was cold");
    let parts = Signal::new(start);
    let mut app = shown(InlineEdit::new(parts.clone()));
    app.click(Role::Button, "is became was");
    app.click(Role::Button, "Keep: is became was");
    assert!(says(&app, "1 change"));
    app.click(Role::Button, "Take all back");
    assert_eq!(parts.get_untracked(), [EditPart::same("It was very cold")]);
}

#[test]
fn a_place_is_found_on_a_street() {
    let picked = Signal::new(String::new());
    let pick = picked.clone();
    let town = Town::new(["North", "South"], ["West", "East"]);
    let mut app = shown(LocationPicker::new(town, move |address| {
        pick.set(address);
    }));
    let pin = center(app.node(Role::Slider, "Place on the map").bounds);
    let far = pin + Offset::new(0.0, 100.0);
    app.drag(pin, far);
    app.settle();
    app.click(Role::Button, "Confirm");
    let north = picked.get_untracked();
    app.drag(far, pin - Offset::new(0.0, 80.0));
    app.settle();
    app.click(Role::Button, "Confirm");
    let south = picked.get_untracked();
    assert_ne!(north, south);
    let streets = ["North", "South", "West", "East"];
    for address in [north, south] {
        assert!(streets.iter().any(|street| address.ends_with(street)));
    }
}

#[test]
fn a_transfer_says_which_step_it_is_at() {
    let transfer = |done| {
        let accounts = [("Me", "USD", 10_000), ("Ann", "EUR", 9_050)];
        let [from, to] = accounts.map(|(name, code, cents)| Account::new(name, code, cents));
        let transfer = CurrencyTransfer::new(from, to, "0.905");
        shown(transfer.steps(["Paid", "Sent"], done))
    };
    let app = transfer(1);
    assert!(says(&app, "1 USD = 0.905 EUR") && says(&app, "90.50"));
    let value = |app: &Harness| app.node(Role::Group, "Progress").value.clone();
    assert_eq!(value(&app).as_deref(), Some("Now: Sent"));
    assert_eq!(value(&transfer(2)).as_deref(), Some("All steps are done"));
}

#[test]
fn code_is_run_again_when_it_is_over() {
    let runs = Signal::new(0);
    let code = |state| {
        let run = runs.clone();
        let code = CodeRun::new("a.rs", "1 + 1", move || {
            run.update(|runs| *runs += 1);
        });
        shown(code.output("2").state(state))
    };
    let mut app = code(RunState::Ready);
    assert!(!says(&app, "2"));
    app.click(Role::Button, "Run");
    let mut app = code(RunState::Running);
    app.click(Role::Button, "Run");
    let mut app = code(RunState::Done(Duration::from_millis(1500)));
    assert!(says(&app, "Ran in 1.5 s") && says(&app, "2"));
    app.click(Role::Button, "Run again");
    assert_eq!(runs.get_untracked(), 2);
}

#[test]
fn a_bar_comes_apart_at_the_current_link() {
    let selected = Signal::new(0);
    let mut app = shown(MorphicNavbar::new(
        "Main",
        ["A", "B", "C"],
        selected.clone(),
    ));
    let gap = |app: &Harness| {
        let [one, two] = ["A", "B"].map(|link| app.node(Role::Link, link).bounds);
        two.origin.x - one.origin.x - one.size.width
    };
    assert!(gap(&app) > 7.0);
    app.click(Role::Link, "C");
    app.settle();
    assert_eq!(selected.get_untracked(), 2);
    assert!(gap(&app).abs() < 0.5);
}

#[test]
fn a_stay_costs_its_nights() {
    let day = |day| Date::new(2026, 6, day).expect("a date");
    let stay = Signal::new(None);
    let booked = Signal::new(None);
    let book = booked.clone();
    let price = move |night| if night == day(17) { 20_000 } else { 10_000 };
    let picker = StayPicker::new(day(12), stay.clone(), price, move |from, to| {
        book.set(Some((from, to)));
    });
    let mut app = Harness::sized(Theme::light(), [400, 800], picker);
    assert!(says(&app, "When do you arrive?"));
    let range = DateRange {
        start: day(16),
        end: Some(day(18)),
    };
    assert_eq!(nights(range).collect::<Vec<_>>(), [day(16), day(17)]);
    stay.set(Some(range));
    app.settle();
    assert!(says(&app, "2 nights") && says(&app, "$300.00"));
    app.click(Role::Button, "Book");
    assert_eq!(booked.get_untracked(), Some((day(16), day(18))));
}
