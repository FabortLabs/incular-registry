//! What the assistant-ui components work out, and what can be pressed.

use crate::support::Harness;
use incular::prelude::*;
use incular_registry_components::ui::{
    assistantui::{
        agent_card::AgentCard,
        background_runs::{BackgroundRuns, Run, RunState},
        comparison_card::{Candidate, ComparisonCard},
        confidence_text::{Claim, Confidence, ConfidenceText},
        connection_notice::{Connection, ConnectionNotice},
        conversation_map::{ConversationMap, Turn},
        cost_meter::{CostMeter, Spent},
        driven_screen::{Act, DrivenScreen},
        effort_picker::{Effort, EffortPicker},
        find_bar::FindBar,
        launcher::Launcher,
        page_frame::PageFrame,
        passages::{Passage, Passages},
        permission_grant::{Grant, PermissionGrant},
        quota_banner::QuotaBanner,
        quoted_pages::QuotedPages,
        read_aloud::ReadAloud,
        refusal::Refusal,
        research_report::{Progress, ResearchReport, Section},
        schedule_card::ScheduleCard,
        score_breakdown::{Criterion, ScoreBreakdown},
        server_list::{Link, Server, ServerList},
        thread_list::{Thread, ThreadList},
        trace_waterfall::{Outcome, Span, TraceWaterfall},
        unfinished::{Rest, Unfinished},
        worked_steps::{Term, WorkedSteps},
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn show(widget: impl Into<Widget>) -> Harness {
    let widget = SizedBox::new().width(480.0).child(widget);
    Harness::new(Theme::light(), widget)
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

fn value(app: &Harness, role: SemanticRole, label: &str) -> String {
    app.node(role, label).value.clone().unwrap_or_default()
}

#[test]
fn a_run_costs_what_its_models_cost() {
    let lines = [
        Spent::new("Large", 48_200, 999, 0.31),
        Spent::new("Small", 1_250_000, 0, 0.12),
    ];
    let dump = show(CostMeter::new(lines, 2.0).currency("€")).dump();
    for text in [
        "€0.43",
        "€2.00 so far",
        "48.2k in, 999 out",
        "1.2M in, 0 out",
    ] {
        assert!(dump.contains(text), "no {text} in {dump}");
    }
}

#[test]
fn a_run_can_be_free() {
    let app = show(CostMeter::new([Spent::new("Own", 10, 10, 0.0)], 0.0));
    assert!(app.dump().contains("$0.00"));
}

#[test]
fn a_limit_says_what_is_left() {
    let app = show(QuotaBanner::new("messages", 47, 50, "Soon"));
    assert!(app.dump().contains("3 messages left"));
    assert_eq!(
        value(&app, SemanticRole::Meter, "messages"),
        "47 of 50 used"
    );
    let app = show(QuotaBanner::new("messages", 60, 50, "Soon"));
    assert!(app.dump().contains("0 messages left"));
    let app = show(QuotaBanner::new("messages", 0, 0, "Never"));
    assert!(app.dump().contains("0 messages left"));
}

#[test]
fn a_score_is_a_weighted_mean() {
    let one = |score, weight| Criterion::new("One", score, weight);
    let total = |criteria: [Criterion; 2]| ScoreBreakdown::new("", 10.0, criteria).total();
    assert!((total([one(9.0, 3.0), one(5.0, 1.0)]) - 8.0).abs() < 1e-5);
    assert!(total([one(9.0, 0.0), one(5.0, 0.0)]).abs() < 1e-5);
}

#[test]
fn a_schedule_can_be_paused() {
    let on = Signal::new(true);
    let card = ScheduleCard::new("News", "Daily", "Tomorrow", on.clone()).ran("Today", false);
    let mut app = show(card);
    assert!(app.dump().contains("Tomorrow") && app.dump().contains("Failed"));
    app.click(SemanticRole::Switch, "News");
    assert!(!on.get());
    assert!(app.dump().contains("Paused") && !app.dump().contains("Tomorrow"));
}

#[test]
fn a_report_counts_its_parts() {
    let sections = [
        Section::new("One", Progress::Done, 1),
        Section::new("Two", Progress::Writing, 0),
    ];
    assert_eq!(
        ResearchReport::new("R", sections).status(),
        "1 of 2 parts, 1 source"
    );
}

#[test]
fn passages_say_how_well_they_fit() {
    let app = show(Passages::new(
        "Why?",
        [Passage::new("a.md", "page 1", 1.7, "Because")],
    ));
    assert!(app.dump().contains("1 passage"));
    assert_eq!(value(&app, SemanticRole::Meter, "How well it fits"), "1.00");
    assert!(
        show(Passages::new("Why?", []))
            .dump()
            .contains("Nothing fits")
    );
}

#[test]
fn a_step_of_a_trace_opens() {
    let trace = TraceWaterfall::new([
        Span::new("Think", 0, 0.0, 1300.0).fact("Tokens", "412"),
        Span::new("Fetch", 1, 200.0, 300.0).outcome(Outcome::Failed),
    ]);
    let mut app = show(trace);
    let said = app.node(SemanticRole::Button, "Fetch").description.clone();
    let said = said.unwrap_or_default();
    assert_eq!(said, "failed, began after 200 ms, took 300 ms");
    assert!(!app.dump().contains("Tokens"));
    app.click(SemanticRole::Button, "Think");
    assert!(app.dump().contains("Tokens"));
    app.click(SemanticRole::Button, "Think");
    assert!(!app.dump().contains("Tokens"));
}

#[test]
fn a_claim_tells_what_it_rests_on() {
    let claims = [Claim::new("It rains.", Confidence::Inferred, "the clouds")];
    let mut app = show(ConfidenceText::new(claims));
    app.click(SemanticRole::Button, "It rains.");
    assert!(app.dump().contains("Inferred: the clouds"));
}

#[test]
fn a_permission_is_answered_once() {
    let (grants, grant) = log();
    let answer = Signal::new(None);
    let ask = PermissionGrant::new("Calendar", "Planner", ["Read"], answer.clone(), grant);
    let mut app = show(ask);
    app.click(SemanticRole::Button, "This session");
    assert_eq!(*grants.borrow(), [Grant::Session]);
    assert_eq!(answer.get(), Some(Grant::Session));
    assert!(app.dump().contains("Allowed for this session"));
    assert!(app.find(SemanticRole::Button, "Always").is_none());
}

#[test]
fn an_answer_is_read_to_its_end() {
    let (spoken, playing) = (Signal::new(0), Signal::new(false));
    let mut app = show(ReadAloud::new(
        "One two  three",
        spoken.clone(),
        playing.clone(),
    ));
    app.click(SemanticRole::Button, "Play");
    for _ in 0..100 {
        app.advance(Duration::from_millis(20));
    }
    assert_eq!((spoken.get(), playing.get()), (2, false));
    app.click(SemanticRole::Button, "Play");
    assert!(spoken.get() < 2, "it begins again");
    app.click(SemanticRole::Button, "1×");
    app.node(SemanticRole::Button, "1.25×");
}

#[test]
fn a_locked_server_asks_to_sign_in() {
    const NONE: [&str; 0] = [];
    let (asked, ask) = log();
    let servers = [
        Server::new("Files", "files", Link::Connected, ["read"]),
        Server::new("Mail", "mail", Link::Locked, NONE),
    ];
    let mut app = show(ServerList::new(servers, Signal::new(None), ask));
    assert!(app.dump().contains("1 of 2 connected"));
    app.click(SemanticRole::Button, "Files");
    assert!(app.dump().contains("read"));
    app.click(SemanticRole::Button, "Mail");
    app.click(SemanticRole::Button, "Sign in");
    assert_eq!(*asked.borrow(), [1]);
}

#[test]
fn a_notice_is_gone_while_online() {
    let (retries, retry) = log();
    let state = Signal::new(Connection::Online);
    let mut app = show(ConnectionNotice::new(state.clone(), move || retry(())));
    assert!(app.nodes().all(|node| node.role != SemanticRole::Status));
    state.set(Connection::Lost);
    app.settle();
    app.click(SemanticRole::Button, "Try again");
    assert_eq!(retries.borrow().len(), 1);
}

#[test]
fn an_agent_is_connected() {
    let connected = Signal::new(false);
    let mut app = show(AgentCard::new("Guide", "Tools", "Knows", connected.clone()));
    app.click(SemanticRole::Button, "Connect");
    assert!(connected.get());
    app.node(SemanticRole::Button, "Connected");
}

#[test]
fn effort_changes_the_budget() {
    let levels = [Effort::new("Low", 2_000), Effort::new("High", 8_000)];
    let mut app = show(EffortPicker::new(levels, Signal::new(Some(0)), 1_000));
    assert_eq!(
        value(&app, SemanticRole::Meter, "Used"),
        "1,000 of 2,000 tokens"
    );
    app.click(SemanticRole::Button, "High");
    assert_eq!(
        value(&app, SemanticRole::Meter, "Used"),
        "1,000 of 8,000 tokens"
    );
}

#[test]
fn only_a_finished_run_opens() {
    let (opened, open) = log();
    let runs = [
        Run::new("A", RunState::Running, "1 s"),
        Run::new("B", RunState::Ready, "2 s"),
    ];
    let runs = BackgroundRuns::new(runs, open);
    assert_eq!(runs.status(), "1 ready");
    assert_eq!(BackgroundRuns::new([], |_| {}).status(), "Nothing runs");
    let mut app = show(runs);
    app.click(SemanticRole::Button, "A");
    app.click(SemanticRole::Button, "B");
    assert_eq!(*opened.borrow(), [1]);
}

#[test]
fn a_page_shows_that_it_loads() {
    let page = PageFrame::new("a.example", Text::new("Hello"));
    let boxed = |page: PageFrame| show(SizedBox::new().height(200.0).child(page));
    assert!(boxed(page.clone()).dump().contains("Hello"));
    let (loads, load) = log();
    let mut app = boxed(page.loading(true).on_reload(move || load(())));
    assert!(!app.dump().contains("Hello"));
    app.click(SemanticRole::Button, "Load again");
    assert_eq!(loads.borrow().len(), 1);
}

#[test]
fn a_driven_screen_tells_what_is_done() {
    let now = Signal::new(0);
    let acts = [
        Act::new("Click", "Save", 0.5, 0.5),
        Act::new("Type", "Ada", 2.0, -1.0),
    ];
    let screen = DrivenScreen::new("a.example", SizedBox::shrink(), acts, now.clone());
    let mut app = show(SizedBox::new().height(200.0).child(screen));
    assert!(app.dump().contains("1 of 2"));
    now.set(1);
    app.settle();
    assert!(app.dump().contains("Ada") && app.dump().contains("2 of 2"));
}

#[test]
fn a_map_goes_to_a_turn() {
    let (went, go) = log();
    let turns = ["One", "Two", "Three"].map(|text| Turn::new("You", text));
    let now = Signal::new(0);
    let mut app = show(ConversationMap::new(turns, now.clone(), go));
    app.click(SemanticRole::Radio, "You: Three");
    assert_eq!((now.get(), went.borrow().clone()), (2, vec![2]));
    app.key(Code::ArrowUp);
    assert_eq!(now.get(), 1);
}

#[test]
fn a_comparison_names_what_is_missing() {
    let options = [
        Candidate::new("A", "1", [Some("Quick"), None]),
        Candidate::new("B", "2", [None]),
    ];
    let app = show(ComparisonCard::new(
        ["Fast", "Cheap"],
        options,
        0,
        "It is quick.",
    ));
    let count = |word: &str| {
        let signs = app.nodes().filter(|node| node.role == SemanticRole::Image);
        signs
            .filter(|node| node.label.as_deref() == Some(word))
            .count()
    };
    assert_eq!((count("Yes"), count("No")), (1, 3));
    assert!(app.dump().contains("Take this"));
}

#[test]
fn something_else_can_be_picked() {
    let (picked, pick) = log();
    let mut app = show(Refusal::new(
        "No",
        "Because",
        "Rule",
        ["This", "That"],
        pick,
    ));
    app.click(SemanticRole::Button, "That");
    assert_eq!(*picked.borrow(), [1]);
}

#[test]
fn a_quote_leads_to_its_page() {
    let (pages, go) = log();
    let chosen = Signal::new(None);
    let quotes = [(4, "Four"), (11, "Eleven")];
    let mut app = show(QuotedPages::new("Rules", 48, quotes, chosen.clone(), go));
    app.click(SemanticRole::Button, "Page 11: Eleven");
    assert_eq!((chosen.get(), pages.borrow().clone()), (Some(1), vec![11]));
}

#[test]
fn a_word_is_found_in_every_turn() {
    let (went, go) = log();
    let bar = FindBar::new(["The tide", "A boat", "TIDES", "Low tide"], go);
    assert_eq!(bar.hits("tide "), [0, 2, 3]);
    assert!(bar.hits("  ").is_empty());
    let mut app = show(bar);
    app.click(SemanticRole::TextField, "Find");
    app.text("tide");
    assert!(app.dump().contains("1 of 3"));
    app.click(SemanticRole::Button, "Previous hit");
    assert!(app.dump().contains("3 of 3"));
    app.click(SemanticRole::Button, "Next hit");
    assert_eq!(went.borrow().last(), Some(&0));
}

#[test]
fn a_draft_is_resumed_or_dropped() {
    let (chosen, choose) = log();
    let mut app = show(Unfinished::new("Not sent", "Hello", "Go on", choose));
    app.click(SemanticRole::Button, "Go on");
    app.click(SemanticRole::Button, "Discard");
    assert_eq!(*chosen.borrow(), [Rest::Resume, Rest::Discard]);
}

#[test]
fn a_calculation_is_read_aloud() {
    let half = Term::fraction([Term::plain("1")], [Term::plain("2")]);
    let steps = WorkedSteps::new("Half").because([Term::plain("x ="), half], "by hand");
    let app = show(steps);
    assert!(app.dump().contains("x = 1 over 2"));
}

#[test]
fn a_launcher_starts_with_a_prompt() {
    let (asked, ask) = log();
    let launcher = Launcher::new("Hello!", ["When is high water?"], ask).unread(2);
    let mut app = show(launcher);
    app.click(SemanticRole::Button, "Open the assistant, 2 unread");
    app.settle();
    app.click(SemanticRole::Button, "When is high water?");
    app.settle();
    assert_eq!(*asked.borrow(), ["When is high water?"]);
    assert!(!app.dump().contains("Hello!"), "it closes");
}

#[test]
fn threads_are_searched_and_chosen() {
    let threads = [
        Thread::new("Tides", "Today").unread(),
        Thread::new("Berths", "Today"),
        Thread::new("Old charts", "Last week"),
    ];
    let chosen = Signal::new(None);
    let mut app = show(ThreadList::new(threads, chosen.clone()));
    assert!(app.dump().contains("Last week"));
    app.click(SemanticRole::Button, "Berths");
    assert_eq!(chosen.get(), Some(1));
    app.click(SemanticRole::TextField, "Search");
    app.text("chart");
    assert!(app.find(SemanticRole::Button, "Berths").is_none());
    assert!(!app.dump().contains("Today"));
    app.click(SemanticRole::Button, "Old charts");
    assert_eq!(chosen.get(), Some(2));
    app.click(SemanticRole::TextField, "Search");
    app.text("zzz");
    assert!(app.dump().contains("Nothing found"));
}
