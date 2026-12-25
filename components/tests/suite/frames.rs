//! The behaviour of the UI Layouts, Eldora UI and Fluid Functionalism
//! components.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    eldoraui::{
        flip_card::FlipCard,
        laptop::Laptop,
        live_button::LiveButton,
        phone::Phone,
        review_thread::{Comment, ReviewThread},
    },
    fluid::{
        copy_field::CopyField,
        file_thumbnail::FileThumbnail,
        table_of_contents::{Heading, TableOfContents},
    },
    theme::Theme,
    uilayouts::{
        flip_countdown::FlipCountdown,
        image_accordion::{ImageAccordion, Picture},
        password_strength::{PasswordStrength, strength},
    },
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(
        Theme::light(),
        SizedBox::new()
            .width(400.0)
            .child(Center::new(content).height_factor(1.0)),
    )
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

fn block() -> Widget {
    SizedBox::new().height(80.0).into()
}

fn width(app: &Harness, label: &str) -> f32 {
    app.node(Role::Button, label).bounds.size.width
}

#[test]
fn a_password_is_as_strong_as_the_rules_it_meets() {
    assert_eq!(
        ["", "abc", "ABCdef12", "Größe 12", "ABCdef1!"].map(strength),
        [0, 1, 4, 4, 5]
    );
}

#[test]
fn a_password_field_ticks_rules_off_and_can_show_the_text() {
    let password = TextEditingController::new();
    let mut app = show(PasswordStrength::new("New password", password.clone()));
    assert!(app.find(Role::ListItem, "A number, not met").is_some());
    app.click(Role::TextField, "New password");
    app.text("Winter7");
    assert_eq!(password.text(), "Winter7");
    assert!(app.find(Role::ListItem, "A number, met").is_some());
    assert!(app.find(Role::ListItem, "A symbol, not met").is_some());
    assert!(app.dump().contains("Fair"));
    app.click(Role::Button, "Show password");
    assert!(app.find(Role::Button, "Hide password").is_some());
}

#[test]
fn a_picture_opens_and_the_others_make_room() {
    let selected = Signal::new(0);
    let pictures = ["Lake", "Forest"].map(|title| Picture::new(title, "Text", block()));
    let mut app = show(ImageAccordion::new(selected.clone(), pictures));
    assert!((width(&app, "Lake") - 346.0).abs() < 0.5);
    app.click(Role::Button, "Forest");
    assert_eq!(selected.get_untracked(), 1);
    assert!((width(&app, "Forest") - 346.0).abs() < 0.5);
    assert!((width(&app, "Lake") - 48.0).abs() < 0.5);
}

#[test]
fn a_countdown_says_the_time_that_is_left() {
    let left = Duration::from_secs(2 * 86_400 + 3 * 3600 + 4 * 60 + 5);
    let app = show(FlipCountdown::new("Launch", left));
    let node = app.node(Role::Image, "Launch");
    assert_eq!(node.value.as_deref(), Some("2 days, 3 hours, 4 minutes"));
}

#[test]
fn a_flip_card_reads_the_side_that_shows() {
    let turned = Signal::new(false);
    let card = FlipCard::new(turned.clone(), ("Question", block()), ("Answer", block()));
    let mut app = show(card);
    app.click(Role::Button, "Question");
    assert!(turned.get_untracked());
    app.click(Role::Button, "Answer");
    assert!(!turned.get_untracked());
}

#[test]
fn a_review_is_answered_and_resolved() {
    let comments = Signal::new(vec![Comment::new("Ada", "now", "Why?")]);
    let resolved = Signal::new(false);
    let (replies, reply) = log();
    let list = comments.clone();
    let thread = ReviewThread::new(
        "x += 1;",
        comments,
        resolved.clone(),
        move |text: String| {
            list.update(|comments| comments.push(Comment::new("You", "now", text.clone())));
            reply(text);
        },
    );
    let mut app = show(thread);
    app.click(Role::Button, "Send reply");
    assert!(replies.borrow().is_empty(), "there is nothing to send");
    app.click(Role::TextArea, "Reply");
    app.text(" Because. ");
    app.click(Role::Button, "Send reply");
    assert_eq!(*replies.borrow(), ["Because."]);
    assert!(app.dump().contains("Because."));
    app.click(Role::Button, "Resolve");
    assert!(resolved.get_untracked());
    assert!(!app.dump().contains("Because."), "a settled thread folds");
    app.click(Role::Button, "Reopen");
    assert!(app.dump().contains("Because."));
}

#[test]
fn a_live_button_is_pressed_by_keyboard() {
    let (pressed, press) = log();
    let mut app = show(LiveButton::new("Watch", move || press(())));
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert_eq!(pressed.borrow().len(), 1);
}

#[test]
fn frames_keep_their_shape_at_any_width() {
    for width in [90.0, 300.0] {
        let button = || LiveButton::new("Inside", || {});
        let app = show(Column::new([
            Widget::from(Phone::new(button()).width(width)),
            Laptop::new(SizedBox::shrink()).width(width).into(),
        ]));
        let screen = app.node(Role::Button, "Inside").bounds.size;
        assert!(screen.width < width && screen.width > width * 0.85);
    }
}

#[test]
fn a_copy_field_says_how_it_went() {
    let works = Signal::new(true);
    let (copied, copy) = log();
    let answer = works.clone();
    let mut app = show(CopyField::new("Link", "a/b", move |text: &str| {
        copy(text.to_owned());
        answer.get_untracked()
    }));
    app.click(Role::Button, "Copy Link");
    assert_eq!(*copied.borrow(), ["a/b"]);
    works.set(false);
    app.click(Role::Button, "Link copied");
    assert!(
        app.find(Role::Button, "Link could not be copied").is_some(),
        "{}",
        app.dump()
    );
}

#[test]
fn a_thumbnail_is_named_after_its_file() {
    for name in ["Report.pdf", ".gitignore", "archive.verylong", "", "a."] {
        let app = show(FileThumbnail::new(name));
        assert!(
            app.nodes().any(|node| node.role == Role::Image
                && node.label.as_deref().unwrap_or_default() == name),
            "{name}"
        );
    }
}

#[test]
fn a_table_of_contents_opens_for_the_keyboard() {
    let (selected, select) = log();
    let headings = [Heading::new("Start"), Heading::new("Colors").level(1)];
    let mut app = show(TableOfContents::new(headings, 0, select));
    let height = |app: &Harness| app.node(Role::Link, "Colors").bounds.size.height;
    let closed = height(&app);
    app.key(Code::Tab);
    app.key(Code::Tab);
    assert!(height(&app) > closed);
    assert_eq!(app.focused(), Some("Colors"));
    app.key(Code::Enter);
    assert_eq!(*selected.borrow(), [1]);
}
