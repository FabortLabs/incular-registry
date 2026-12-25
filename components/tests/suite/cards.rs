//! The behaviour of the React95, Bklit UI and Tool UI components.

use crate::support::{Harness, center};
use incular::{
    prelude::*,
    semantics::{CheckedState, Role, SemanticNode},
};
use incular_registry_components::ui::{
    bklit::{
        box_plot::{BoxPlot, Spread},
        funnel_chart::FunnelChart,
        sankey::Sankey,
        treemap::Treemap,
        waterfall_chart::{Step, WaterfallChart},
    },
    evilcharts::chart::Scale,
    react95,
    theme::Theme,
    toolui::{
        approval_card::{ApprovalCard, Decision},
        choices::Answer,
        citation::Citation,
        code_diff::{Change, CodeDiff, compare},
        message_draft::{DraftState, MessageDraft},
        option_list::OptionList,
        parameter_slider::{Parameter, ParameterSlider},
        plan::{Plan, Task},
        question_flow::{Question, QuestionFlow},
        task_state::TaskState,
    },
};
use std::{cell::RefCell, rc::Rc};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), Container::new().width(400.0).child(content))
}

fn chart(content: impl Into<Widget>) -> Harness {
    show(SizedBox::new().height(240.0).child(content))
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

fn value<'a>(app: &'a Harness, role: Role, label: &str) -> &'a str {
    app.node(role, label).value.as_deref().unwrap_or_default()
}

fn receipt(app: &Harness) -> Option<&SemanticNode> {
    app.nodes().find(|node| node.role == Role::Status)
}

fn answers() -> [Answer; 3] {
    [
        Answer::new("Train").description("4 hours"),
        Answer::new("Bus"),
        Answer::new("Plane"),
    ]
}

#[test]
fn classic_controls_work_with_the_mouse_and_the_keyboard() {
    let (checked, choice) = (Signal::new(false), Signal::new(1));
    let (closed, close) = log();
    let window = react95::window::Window::new(
        "Settings",
        Column::new([
            Widget::from(react95::checkbox::Checkbox::new("Sounds", checked.clone())),
            react95::radio_group::RadioGroup::new(
                "Size",
                choice.clone(),
                [(1, "Small"), (2, "Large")],
            )
            .into(),
        ])
        .main_axis_size(MainAxisSize::Min),
    )
    .on_close(move || close(()));
    let mut app = show(window);
    app.click(Role::Checkbox, "Sounds");
    assert!(checked.get_untracked());
    app.click(Role::Radio, "Small");
    app.key(Code::ArrowDown);
    assert_eq!(choice.get_untracked(), 2);
    assert_eq!(app.focused(), Some("Large"));
    app.click(Role::Button, "Close");
    assert_eq!(closed.borrow().len(), 1);
}

#[test]
fn classic_tabs_show_one_panel_and_move_with_arrow_keys() {
    let tab = |value, label: &'static str, text: &'static str| {
        react95::tabs::Tab::new(value, label, move || Text::new(text).into())
    };
    let selected = Signal::new(0);
    let mut app = show(react95::tabs::Tabs::new(
        "Taskbar",
        selected.clone(),
        [
            tab(0, "General", "first panel"),
            tab(1, "About", "second panel"),
        ],
    ));
    app.click(Role::Tab, "General");
    app.key(Code::ArrowRight);
    assert_eq!(selected.get_untracked(), 1);
    let dump = app.dump();
    assert!(dump.contains("second panel") && !dump.contains("first panel"));
}

#[test]
fn a_classic_field_submits_on_enter_unless_disabled() {
    let (sent, send) = log();
    let text = TextEditingController::new();
    let field = react95::text_input::TextInput::new("Open", text.clone()).on_submit(send);
    let mut app = show(field.clone());
    app.click(Role::TextField, "Open");
    app.text("paint");
    app.key(Code::Enter);
    assert_eq!(*sent.borrow(), ["paint"]);

    let mut app = show(field.enabled(false));
    app.click(Role::TextField, "Open");
    app.text("x");
    assert_eq!(text.text(), "paint");
}

#[test]
fn a_disabled_classic_button_does_nothing() {
    let (pressed, press) = log();
    let button = react95::button::Button::new("Apply").on_press(move || press(()));
    show(button.clone()).click(Role::Button, "Apply");
    show(button.enabled(false)).click(Role::Button, "Apply");
    assert_eq!(pressed.borrow().len(), 1);
}

#[test]
fn a_spread_has_quartiles_and_sets_outliers_apart() {
    assert_eq!(Spread::of([]), None);
    assert_eq!(Spread::of([f32::NAN]), None);
    let spread = Spread::of([5.0, 1.0, 4.0, 2.0, 3.0, 40.0, f32::INFINITY]);
    let expected = Spread {
        whiskers: [1.0, 5.0],
        quartiles: [2.25, 3.5, 4.75],
        outliers: vec![40.0],
    };
    assert_eq!(spread, Some(expected));
    let app = chart(BoxPlot::new(
        "Times",
        [("Mon", vec![1.0, 2.0, 3.0]), ("Tue", vec![])],
    ));
    let spoken = value(&app, Role::Image, "Times");
    assert!(spoken.contains("Mon: Highest 3") && spoken.contains("Median 2"));
}

#[test]
fn a_fitting_scale_need_not_start_at_zero() {
    let scale = Scale::fitting([102.0, 118.0]);
    assert!(scale.low > 90.0 && scale.low <= 102.0 && scale.high >= 118.0);
    let flat = Scale::fitting([7.0, 7.0]);
    assert!(flat.high > flat.low);
    let empty = Scale::fitting([]);
    assert!(empty.high > empty.low);
}

#[test]
fn a_waterfall_adds_up_its_steps() {
    let app = chart(WaterfallChart::new(
        "Cash",
        [
            ("Start", Step::Change(100.0)),
            ("Rent", Step::Change(-30.0)),
            ("Broken", Step::Change(f32::NAN)),
            ("End", Step::Total),
        ],
    ));
    let spoken = value(&app, Role::Image, "Cash");
    let end = spoken.rsplit("; ").next();
    assert!(end.is_some_and(|end| end.contains("70")), "{spoken}");
}

#[test]
fn a_sankey_leaves_out_flows_that_go_in_circles() {
    let app = chart(Sankey::new(
        "Energy",
        [
            ("Sun", "Grid", 30.0),
            ("Wind", "Grid", 20.0),
            ("Grid", "Homes", 50.0),
            ("Homes", "Sun", 10.0),
            ("Grid", "Grid", 5.0),
            ("Grid", "Nothing", -1.0),
        ],
    ));
    assert_eq!(
        value(&app, Role::Image, "Energy"),
        "Sun: 30, 30 to Grid; Grid: 50, 50 to Homes; Wind: 20, 20 to Grid; Homes: 50"
    );
}

#[test]
fn parts_of_a_whole_are_sorted_and_have_a_share() {
    let app = chart(Treemap::new(
        "Disk",
        [("Music", 25.0), ("Video", 75.0), ("Empty", 0.0)],
    ));
    assert_eq!(
        value(&app, Role::Image, "Disk"),
        "Video: 75 (75%); Music: 25 (25%)"
    );
    let app = chart(FunnelChart::new(
        "Sales",
        [("Visits", 200.0), ("Orders", 25.0)],
    ));
    assert_eq!(
        value(&app, Role::Image, "Sales"),
        "Visits: 200 (100%); Orders: 25 (12.5%)"
    );
}

#[test]
fn an_approval_is_given_once() {
    let decision = Signal::new(None);
    let (decided, decide) = log();
    let card = ApprovalCard::new("Send it?", decision.clone()).on_decide(decide);
    let mut app = show(card);
    assert!(receipt(&app).is_none());
    app.click(Role::Button, "Approve");
    assert_eq!(decision.get_untracked(), Some(Decision::Approved));
    assert_eq!(*decided.borrow(), [Decision::Approved]);
    assert!(app.find(Role::Button, "Approve").is_none());
    let label = receipt(&app).and_then(|node| node.label.as_deref());
    assert_eq!(label, Some("Approved: Send it?"));
}

#[test]
fn one_answer_replaces_the_other() {
    let answer = Signal::new(None);
    let mut app = show(OptionList::new("How?", answer.clone(), answers()));
    app.click(Role::Button, "Confirm");
    assert_eq!(answer.get_untracked(), None, "nothing is chosen yet");
    app.click(Role::Radio, "Train, 4 hours");
    app.key(Code::ArrowDown);
    assert_eq!(app.focused(), Some("Bus"));
    app.click(Role::Button, "Confirm");
    assert_eq!(answer.get_untracked(), Some(vec![1]));
    let label = receipt(&app).and_then(|node| node.label.as_deref());
    assert_eq!(label, Some("Bus: How?"));
}

#[test]
fn several_answers_are_reported_in_their_order() {
    let answer = Signal::new(None);
    let (confirmed, confirm) = log();
    let list = OptionList::new("How?", answer, answers())
        .several()
        .on_confirm(move |places| confirm(places.to_vec()));
    let mut app = show(list);
    app.click(Role::Checkbox, "Plane");
    app.click(Role::Checkbox, "Bus");
    app.click(Role::Checkbox, "Train, 4 hours");
    app.click(Role::Checkbox, "Bus");
    app.click(Role::Button, "Confirm 2");
    assert_eq!(*confirmed.borrow(), [vec![0, 2]]);
}

#[test]
fn a_question_flow_goes_back_without_losing_answers() {
    let (finished, finish) = log();
    let questions = [
        Question::new("How?", answers()),
        Question::new("When?", [Answer::new("Today"), Answer::new("Later")]),
    ];
    let flow =
        QuestionFlow::new("Trip", questions).on_finish(move |answers| finish(answers.to_vec()));
    let mut app = show(flow);
    app.click(Role::Radio, "Plane");
    app.click(Role::Button, "Next");
    app.click(Role::Radio, "Later");
    app.click(Role::Button, "Back");
    let plane = app.node(Role::Radio, "Plane");
    assert_eq!(plane.state.checked, Some(CheckedState::Checked));
    app.click(Role::Button, "Next");
    app.click(Role::Button, "Finish");
    assert_eq!(*finished.borrow(), [vec![vec![2], vec![1]]]);
    assert!(app.dump().contains("Later"));
    assert!(app.find(Role::Button, "Finish").is_none());
}

#[test]
fn a_draft_is_sent_or_discarded() {
    let draft = |state: &Signal<DraftState>| {
        let to = ["Ada", "Grace", "Linus", "Ken", "Dennis"];
        MessageDraft::new(to, "Lunch", "At noon?", state.clone())
    };
    let (state, (sent, send)) = (Signal::new(DraftState::Waiting), log());
    let mut app = show(draft(&state).on_send(move || send(())));
    app.click(Role::Button, "Send");
    assert_eq!(state.get_untracked(), DraftState::Sent);
    assert_eq!(sent.borrow().len(), 1);
    let label = receipt(&app).and_then(|node| node.label.as_deref());
    assert_eq!(label, Some("Sent: Lunch to Ada, Grace, Linus and 2 more"));

    let state = Signal::new(DraftState::Waiting);
    show(draft(&state)).click(Role::Button, "Discard");
    assert_eq!(state.get_untracked(), DraftState::Discarded);
}

#[test]
fn parameters_are_applied_together_and_reset() {
    let (applied, apply) = log();
    let parameters = [
        Parameter::new("Bass", 3.0, -12.0, 12.0)
            .step(0.5)
            .unit(" dB"),
        Parameter::new("Treble", 0.0, -12.0, 12.0),
    ];
    let mut app = show(ParameterSlider::new(
        "Sound",
        parameters,
        move |values: &[f64]| apply(values.to_vec()),
    ));
    assert_eq!(value(&app, Role::Slider, "Bass"), "3.0 dB");
    app.click(Role::Slider, "Treble");
    app.key(Code::Home);
    app.click(Role::Button, "Apply");
    app.click(Role::Button, "Reset");
    app.click(Role::Button, "Apply");
    assert_eq!(*applied.borrow(), [vec![3.0, -12.0], vec![3.0, 0.0]]);
}

#[test]
fn a_plan_folds_away_later_tasks() {
    let tasks = ["One", "Two", "Three"].map(|name| Task::new(name, TaskState::Done));
    let mut app = show(Plan::new("Work", tasks).shown(2));
    assert!(app.find(Role::ListItem, "Two, Done").is_some());
    assert!(app.find(Role::ListItem, "Three, Done").is_none());
    app.click(Role::Button, "1 more");
    assert!(app.find(Role::ListItem, "Three, Done").is_some());
}

#[test]
fn a_diff_keeps_what_both_texts_share() {
    use Change::{Added, Kept, Removed};
    assert_eq!(compare("", ""), []);
    assert_eq!(compare("a", ""), [(Removed, "a")]);
    assert_eq!(compare("", "a"), [(Added, "a")]);
    assert_eq!(
        compare("a\nb\nc\nd", "a\nc\nx\nd"),
        [
            (Kept, "a"),
            (Removed, "b"),
            (Kept, "c"),
            (Added, "x"),
            (Kept, "d")
        ]
    );
    let app = show(CodeDiff::new("a.rs", "a\nb", "a\nc"));
    let spoken = value(
        &app,
        Role::Group,
        "Changes in a.rs, lines added: 1, removed: 1",
    );
    assert_eq!(spoken, "a\nremoved: b\nadded: c");
}

#[test]
fn a_citation_opens_its_source() {
    let (opened, open) = log();
    let mut app = show(Citation::new("Tides", "example.org").on_open(move || open(())));
    let position = center(app.node(Role::Link, "Tides, example.org").bounds);
    app.click_at(position);
    assert_eq!(opened.borrow().len(), 1);
}
