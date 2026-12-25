//! The behaviour of the parts of a conversation.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    attachment::{Attachment, AttachmentState},
    bubble::{Bubble, bubbles},
    marker::Marker,
    message_scroller::{MessageScroller, MessageScrollerHandle},
    questionnaire::{Choice, Question, Questionnaire, Response},
    theme::Theme,
    trace::{Trace, TraceStep},
};
use std::{cell::RefCell, rc::Rc};

fn show(width: f32, content: impl Into<Widget>) -> Harness {
    let content = SizedBox::new().width(width).child(content);
    Harness::sized(Theme::light(), [900, 800], Center::new(content))
}

/// A list that grows by one with every callback.
fn log() -> (Rc<RefCell<Vec<&'static str>>>, impl Fn(&'static str)) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let write = log.clone();
    (log, move |entry| write.borrow_mut().push(entry))
}

#[test]
fn attachments_open_retry_and_go() {
    let (log, write) = log();
    let write = Rc::new(write);
    let on = |entry: &'static str| {
        let write = write.clone();
        move || write(entry)
    };
    let file = Attachment::new("notes.txt")
        .detail("No connection")
        .state(AttachmentState::Failed)
        .on_open(on("open"))
        .on_retry(on("retry"))
        .on_remove(on("remove"));
    let mut app = show(400.0, file);
    let names: Vec<String> = app
        .nodes()
        .filter(|node| node.role == Role::Button)
        .filter_map(|node| node.label.clone())
        .collect();
    assert_eq!(names.len(), 3, "{names:?}");
    for name in &names {
        app.click(Role::Button, name);
    }
    assert_eq!(*log.borrow(), ["open", "retry", "remove"], "{names:?}");
}

#[test]
fn bubbles_and_markers_can_be_pressed() {
    let (log, write) = log();
    let write = Rc::new(write);
    let (bubble, marker) = (write.clone(), write);
    let content = Column::new([
        bubbles([Bubble::new("Yes").on_press(move || bubble("bubble"))]),
        Marker::new("Changed the branch")
            .on_press(move || marker("marker"))
            .into(),
    ])
    .main_axis_size(MainAxisSize::Min);
    let mut app = show(400.0, content);
    app.click(Role::Button, "Yes");
    app.click(Role::Button, "Changed the branch");
    assert_eq!(*log.borrow(), ["bubble", "marker"]);
}

fn message(index: u32) -> Widget {
    let text = Text::new(format!("Message {index}"));
    SizedBox::new().height(60.0).child(text).into()
}

fn top(app: &Harness, index: u32) -> Option<f32> {
    let label = format!("Message {index}");
    let node = app
        .nodes()
        .find(|node| node.label.as_deref() == Some(&label))?;
    Some(node.bounds.origin.y)
}

const TO_END: &str = "Scroll to the newest";

#[test]
fn a_conversation_keeps_to_the_newest_message() {
    let count = Signal::new(20_u32);
    let shown = count.clone();
    let mut app = Harness::from_build([640, 480], move || {
        MessageScroller::new("Chat", (0..shown.get()).map(message)).into()
    });
    app.settle();
    let last = top(&app, 19).expect("the last message shows");
    assert!((300.0..480.0).contains(&last), "{last}");
    assert!(app.find(Role::Button, TO_END).is_none());

    count.set(21);
    app.settle();
    let next = top(&app, 20).expect("the new message shows");
    assert!((next - last).abs() < 1.0, "{next} {last}");

    // Someone who reads further up is left alone.
    app.wheel(Offset::new(320.0, 240.0), -300.0);
    app.settle();
    let before = top(&app, 14);
    count.set(22);
    app.settle();
    assert_eq!(top(&app, 14), before);
    app.click(Role::Button, TO_END);
    let end = top(&app, 21).expect("the newest message shows");
    assert!((end - last).abs() < 1.0, "{end} {last}");
    assert!(app.find(Role::Button, TO_END).is_none());
}

#[test]
fn a_handle_goes_to_a_message() {
    let handle = MessageScrollerHandle::new();
    let given = handle.clone();
    let mut app = Harness::from_build([640, 480], move || {
        MessageScroller::new("Chat", (0..30).map(message))
            .handle(given.clone())
            .into()
    });
    app.settle();
    handle.to_item(10);
    app.settle();
    let tenth = top(&app, 10).expect("the message shows");
    assert!((0.0..40.0).contains(&tenth), "{tenth}");
    handle.to_start();
    app.settle();
    let first = top(&app, 0).expect("the first message shows");
    assert!((0.0..40.0).contains(&first), "{first}");
    handle.to_end();
    app.settle();
    assert!(top(&app, 29).is_some_and(|top| top > 300.0));
    // One that does not exist is the end.
    handle.to_item(400);
    app.settle();
    assert!(top(&app, 29).is_some());
}

#[test]
fn a_trace_shows_what_a_step_did() {
    let steps = [
        TraceStep::new("Read").content(|| Text::new("four files").into()),
        TraceStep::new("Wrote"),
    ];
    let mut app = show(400.0, Trace::new("Work", steps));
    let shown = |app: &Harness| app.dump().contains("four files");
    assert!(!shown(&app));
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert!(shown(&app), "{}", app.dump());
    app.key(Code::Enter);
    assert!(!shown(&app));
}

#[test]
fn a_questionnaire_collects_the_answers() {
    let sent: Rc<RefCell<Vec<Vec<Response>>>> = Rc::default();
    let sink = sent.clone();
    let questions = [
        Question::one("How?", ["Train", "Plane"].map(Choice::new)),
        Question::several("What?", ["Hotel", "Museum"].map(Choice::new)),
        Question::text("More?", "Wishes").optional(),
    ];
    let form = Questionnaire::new("Trip", questions)
        .submit("Send")
        .on_submit(move |responses| sink.borrow_mut().push(responses.to_vec()));
    let mut app = show(400.0, form);

    // Nothing is chosen yet, and this question needs an answer.
    app.click(Role::Button, "Next");
    assert!(app.dump().contains("Choose an answer to go on."));
    app.click(Role::Radio, "Train");
    app.character(Code::Digit2, "2");
    app.click(Role::Button, "Next");
    app.click(Role::Checkbox, "Hotel");
    app.click(Role::Checkbox, "Museum");
    app.click(Role::Checkbox, "Hotel");
    // The first answer is still there.
    app.click(Role::Button, "Previous");
    app.click(Role::Button, "Next");
    app.click(Role::Button, "Next");
    app.click(Role::Button, "Send");
    let sent = sent.borrow();
    let [responses] = sent.as_slice() else {
        panic!("sent {} times", sent.len());
    };
    let chosen: Vec<Vec<usize>> = responses
        .iter()
        .map(|response| response.chosen.clone())
        .collect();
    assert_eq!(chosen, [vec![1], vec![1], vec![]]);
}
