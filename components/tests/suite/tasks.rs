//! Kokonut UI's shortcuts, saving, completions, checks and tasks, used with
//! the pointer and the keyboard.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    kokonutui::{
        chat_checkout::{ChatCheckout, CheckoutItem, Payment},
        check_alert::{Check, CheckAlert, CheckState, Deployment},
        command_button::{CommandButton, CommandKey, CommandKeys},
        diff_review::{Decision, Decisions, DiffReview, FileEdit},
        inline_completion::{Completion, InlineCompletion},
        meeting_picker::{Booking, MeetingPicker, MeetingTime},
        save_button::{Collection, SaveButton},
        task_toaster::{TaskToast, TaskToaster, TaskToasts},
    },
    theme::Theme,
};
use std::{cell::Cell, cell::RefCell, rc::Rc, time::Duration};

fn counter() -> (Rc<Cell<u32>>, impl Fn() + Clone + 'static) {
    let count = Rc::new(Cell::new(0));
    let told = count.clone();
    (count, move || told.set(told.get() + 1))
}

#[test]
fn a_command_is_given_with_the_button_or_its_keys() {
    let (count, tell) = counter();
    let keys = CommandKeys::new();
    let key = CommandKey::new(Code::KeyK, "K").shift();
    let button = CommandButton::new("Search", key, &keys, tell);
    let mut harness = Harness::new(Theme::light(), keys.listen(button));
    harness.click(Role::Button, "Search");
    assert_eq!(count.get(), 1);
    let k = KeyboardKey::Character("k".into());
    harness.key_as(Code::KeyK, &k, Modifiers::CONTROL | Modifiers::SHIFT);
    assert_eq!(count.get(), 2);
    // Without all of its keys it is another shortcut.
    harness.key_as(Code::KeyK, &k, Modifiers::CONTROL);
    harness.key(Code::KeyK);
    assert_eq!(count.get(), 2);
}

#[test]
fn saving_uses_the_last_collection_and_offers_another() {
    let color = Theme::light().primary;
    let all = Signal::new(vec![
        Collection::new("Trips", color, 12),
        Collection::new("Food", color, 3),
    ]);
    let saved = Signal::new(None);
    let mut harness = Harness::new(Theme::light(), SaveButton::new(all.clone(), saved.clone()));
    harness.click(Role::Button, "Save");
    assert_eq!(saved.get_untracked(), Some(0));
    harness.settle();
    harness.click(Role::Button, "Change");
    harness.settle();
    harness.click(Role::Button, "Food, 3 saved");
    assert_eq!(saved.get_untracked(), Some(1));
    harness.settle();
    harness.click(Role::Button, "Change");
    harness.settle();
    harness.click(Role::TextField, "New collection");
    harness.text("Someday");
    harness.click(Role::Button, "Create");
    assert_eq!(all.get_untracked().len(), 3);
    assert_eq!(saved.get_untracked(), Some(2));
    // Off, and on again in the same place.
    harness.click(Role::Button, "Save");
    assert_eq!(saved.get_untracked(), None);
    harness.click(Role::Button, "Save");
    assert_eq!(saved.get_untracked(), Some(2));
    harness.key(Code::Escape);
    assert!(harness.find(Role::Button, "Change").is_none());
}

#[test]
fn what_is_offered_is_typed_through_or_taken() {
    let text = TextEditingController::new();
    let completion = Completion::new();
    let asked = Rc::new(RefCell::new(Vec::new()));
    let told = asked.clone();
    let field = InlineCompletion::new("Message", text.clone(), completion.clone(), move |text| {
        told.borrow_mut().push(text);
    })
    .delay(Duration::from_secs(2));
    let mut harness = Harness::new(Theme::light(), field);
    harness.click(Role::TextArea, "Message");
    harness.text("See");
    assert_eq!(*asked.borrow(), [""; 0]);
    harness.advance(Duration::from_secs(2));
    harness.settle();
    assert_eq!(*asked.borrow(), ["See"]);
    completion.offer(" you at noon");
    harness.settle();
    // The same letters eat into it.
    harness.text(" y");
    assert_eq!(completion.get(), "ou at noon");
    harness.key(Code::ArrowRight);
    assert_eq!(text.text(), "See you ");
    harness.key(Code::Tab);
    assert_eq!(text.text(), "See you at noon");
    assert_eq!(completion.get(), "");
    completion.offer(" tomorrow");
    harness.settle();
    harness.key(Code::Escape);
    assert_eq!(completion.get(), "");
    // Other letters drop it.
    completion.offer(" tomorrow");
    harness.settle();
    harness.text("?");
    assert_eq!(completion.get(), "");
    assert_eq!(text.text(), "See you at noon?");
}

#[test]
fn an_alert_leads_from_failed_checks_to_the_deployment() {
    let checks = Signal::new(vec![
        Check::passed("Build"),
        Check::failed("Tests", "2 failed"),
    ]);
    let deployment = Signal::new(Deployment::Waiting);
    let (retry, deploy) = (checks.clone(), deployment.clone());
    let (shown, state) = (checks.clone(), deployment.clone());
    let alert = Builder::new(move |_| {
        let (retry, deploy) = (retry.clone(), deploy.clone());
        CheckAlert::new("main", shown.get())
            .deployment(state.get())
            .on_retry(move || retry.update(|checks| checks[1].state = CheckState::Running))
            .on_deploy(move || {
                deploy.set(Deployment::Running(0.5));
            })
            .into()
    });
    let mut harness = Harness::new(Theme::light(), alert);
    assert!(harness.dump().contains("1 of 2 checks failed on main"));
    harness.click(Role::Button, "Retry 1 failed");
    harness.advance(Duration::from_millis(400));
    assert!(harness.dump().contains("1 left on main"));
    assert!(harness.find(Role::Button, "Deploy").is_none());
    checks.update(|checks| checks[1].state = CheckState::Passed);
    harness.settle();
    assert!(!harness.dump().contains("2 failed"));
    harness.click(Role::Button, "Hide checks");
    harness.settle();
    assert!(!harness.dump().contains("Passed"));
    harness.click(Role::Button, "Deploy");
    harness.settle();
    assert!(harness.find(Role::Button, "Show checks").is_none());
    deployment.set(Deployment::Done);
    harness.settle();
    assert!(harness.dump().contains("Live on production"));
}

#[test]
fn tasks_stay_until_they_are_done() {
    let toasts = TaskToasts::new();
    let page = SizedBox::new().width(600.0).height(400.0);
    let toaster = TaskToaster::new(toasts.clone(), page);
    let mut harness = Harness::new(Theme::light(), toaster);
    let id = toasts.start(TaskToast::working("Exporting").part(0.2));
    harness.settle();
    harness.advance(Duration::from_secs(10));
    assert!(harness.dump().contains("Exporting"));

    // An action that starts it again leaves it there.
    let own = toasts.clone();
    let failed = TaskToast::failed("Not exported").action("Retry", move || {
        own.update(id, TaskToast::working("Again"));
    });
    toasts.update(id, failed);
    harness.settle();
    harness.click(Role::Button, "Retry");
    harness.advance(Duration::from_millis(500));
    assert!(harness.dump().contains("Again"));

    toasts.update(id, TaskToast::done("Exported"));
    harness.advance(Duration::from_millis(500));
    // Not while the pointer is on it.
    let place = center(harness.node(Role::Button, "Dismiss").bounds);
    harness.move_to(place);
    harness.advance(Duration::from_secs(10));
    assert!(harness.dump().contains("Exported"));
    harness.move_to(Offset::new(5.0, 5.0));
    harness.advance(Duration::from_secs(1));
    harness.advance(Duration::from_secs(6));
    harness.settle();
    assert!(!harness.dump().contains("Exported"));
}

#[test]
fn an_order_is_paid_for_as_many_as_were_picked() {
    let count = Signal::new(1);
    let payment = Signal::new(Payment::Open(None));
    let asked = Rc::new(Cell::new(0));
    let told = asked.clone();
    let coffee = CheckoutItem::new("Coffee", "250 g", 1900).most(2);
    let order = ChatCheckout::new(
        "Roasters",
        coffee,
        count.clone(),
        payment.clone(),
        move |total| {
            told.set(total);
        },
    )
    .tax(800);
    let mut harness = Harness::new(Theme::light(), order);
    assert!(harness.find(Role::Button, "Pay $20.52").is_some());
    harness.click(Role::Button, "One less");
    assert_eq!(count.get_untracked(), 1);
    harness.click(Role::Button, "One more");
    harness.click(Role::Button, "One more");
    assert_eq!(count.get_untracked(), 2);
    harness.settle();
    harness.click(Role::Button, "Pay $41.04");
    assert_eq!(asked.get(), 4104);
    // It cannot be paid twice.
    harness.click(Role::Button, "Paying");
    assert_eq!(payment.get_untracked(), Payment::Running);
    payment.set(Payment::Open(Some("The card was declined".to_owned())));
    harness.settle();
    assert!(harness.dump().contains("The card was declined"));
    harness.click(Role::Button, "Pay $41.04");
    payment.set(Payment::Paid("7F2K".to_owned()));
    harness.settle();
    harness.advance(Duration::from_secs(1));
    harness.settle();
    assert!(harness.dump().contains("Paid $41.04 to Roasters"));
    assert!(harness.dump().contains("#7F2K"));
}

#[test]
fn a_time_is_picked_with_the_arrow_keys_and_booked() {
    let booking = Signal::new(Booking::Open(None));
    let booked = Rc::new(Cell::new(None));
    let told = booked.clone();
    let times = [
        MeetingTime::new("Tue", "Nov", 11, (600, 630)),
        MeetingTime::new("Wed", "Nov", 12, (870, 900)),
    ];
    let picker = MeetingPicker::new("Sync", "Priya Shah", times, booking.clone(), move |time| {
        told.set(Some(time));
    });
    let mut harness = Harness::new(Theme::light(), picker);
    harness.click(Role::Radio, "Tue · 10:00 – 10:30");
    harness.key(Code::ArrowDown);
    harness.settle();
    harness.click(Role::Button, "Book Wed");
    assert_eq!(booked.get(), Some(1));
    booking.set(Booking::Open(Some("Just taken".to_owned())));
    harness.settle();
    assert!(harness.dump().contains("Just taken"));
    harness.click(Role::Button, "Book Wed");
    booking.set(Booking::Booked);
    harness.settle();
    assert!(harness.dump().contains("Invite sent to Priya"));
    assert!(harness.find(Role::Radio, "Tue · 10:00 – 10:30").is_none());
}

#[test]
fn changes_are_kept_or_taken_back_file_by_file() {
    let decisions = Signal::new(Decisions::new());
    let files = [
        FileEdit::created("a.rs", "one\ntwo"),
        FileEdit::new("src/b.rs", 7, "old\nsame", "new\nsame"),
        FileEdit::new("src/c.rs", 1, "gone", ""),
    ];
    assert_eq!(files[1].counts(), (1, 1));
    let mut harness = Harness::new(Theme::light(), DiffReview::new(files, decisions.clone()));
    harness.click(Role::Button, "src/b.rs, lines added: 1, removed: 1");
    harness.settle();
    let lines = harness.node(Role::Group, "Changes in src/b.rs");
    assert_eq!(
        lines.value.as_deref(),
        Some("removed: old\nadded: new\nsame")
    );
    harness.click(Role::Button, "Reject src/b.rs");
    harness.settle();
    assert!(harness.find(Role::Group, "Changes in src/b.rs").is_none());
    harness.click(Role::Button, "Accept all");
    harness.settle();
    assert!(harness.dump().contains("2 of 3 kept"));
    let told = decisions.get_untracked();
    assert_eq!(told.get("src/b.rs"), Some(&Decision::TakenBack));
    assert_eq!(told.get("a.rs"), Some(&Decision::Kept));
    harness.click(Role::Button, "Undo for a.rs");
    assert_eq!(decisions.get_untracked().len(), 2);
    assert!(harness.find(Role::Button, "Accept a.rs").is_some());
}
