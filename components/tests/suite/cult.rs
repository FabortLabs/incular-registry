//! What the Cult UI components do when they are used.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    button::Button,
    cult::{
        carousel_ring::CarouselRing,
        circuit_board::{CircuitBoard, CircuitNode},
        direction_tabs::DirectionTabs,
        expandable_card::ExpandableCard,
        expandable_screen::ExpandableScreen,
        family_drawer::FamilyDrawer,
        feature_carousel::{Feature, FeatureCarousel},
        hold_timer::HoldTimer,
        instructions::{Instruction, Instructions},
        intro_disclosure::{IntroDisclosure, IntroStep},
        keyboard::Keyboard,
        morph_surface::MorphSurface,
        onboarding::{Onboarding, OnboardingPage, choices},
        prompt_library::{Prompt, PromptLibrary},
        side_panel::SidePanel,
        wizard::{Wizard, WizardStep},
    },
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn sized(content: impl Into<Widget>) -> Harness {
    let content = SizedBox::new().width(400.0).child(content);
    Harness::new(Theme::light(), content)
}

fn text(text: &str) -> Widget {
    Text::new(text).into()
}

fn says(app: &Harness, text: &str) -> bool {
    app.nodes().any(|node| {
        let label = node.label.as_deref();
        label.is_some_and(|label| label.contains(text))
    })
}

#[test]
fn a_side_panel_opens_and_gives_focus_back() {
    let open = Signal::new(false);
    let mut app = sized(SidePanel::new("Invite", open.clone(), || text("Inside")));
    app.click(Role::Button, "Invite");
    app.settle();
    assert!(says(&app, "Inside"));
    app.key(Code::Enter);
    app.settle();
    assert!(!open.get_untracked());
    app.key(Code::Enter);
    assert!(open.get_untracked());
}

#[test]
fn a_direction_tab_shows_its_panel() {
    let tabs = DirectionTabs::new("Plans", Signal::new(0))
        .tab("Free", || text("One"))
        .tab("Team", || text("Two"));
    let mut app = sized(tabs);
    app.click(Role::Radio, "Team");
    app.settle();
    assert!(says(&app, "Two") && !says(&app, "One"));
}

#[test]
fn a_ring_turns_to_the_next_card_and_around() {
    let cards = ["One", "Two", "Three"].map(|name| (name, text(name)));
    let mut app = sized(CarouselRing::new("Cards", cards));
    assert!(says(&app, "One") && !says(&app, "Two"));
    app.click(Role::Button, "Next");
    app.settle();
    assert!(says(&app, "Two") && !says(&app, "One"));
    for _ in 0..2 {
        app.click(Role::Button, "Previous");
        app.settle();
    }
    assert!(says(&app, "Three"));
}

#[test]
fn a_morphing_surface_sends_what_was_written() {
    let sent = Rc::new(RefCell::new(Vec::new()));
    let list = sent.clone();
    let mut app = sized(MorphSurface::new("Ask", move |text| {
        list.borrow_mut().push(text);
    }));
    app.click(Role::Button, "Ask");
    app.settle();
    app.text("Why?");
    app.click(Role::Button, "Send");
    app.settle();
    assert_eq!(*sent.borrow(), ["Why?"]);
    assert!(says(&app, "Thank you"));
}

#[test]
fn a_morphing_surface_goes_small_with_escape() {
    let mut app = sized(MorphSurface::new("Ask", |_| {}));
    app.click(Role::Button, "Ask");
    app.settle();
    app.key(Code::Escape);
    app.settle();
    assert!(app.find(Role::Button, "Send").is_none());
    assert!(app.find(Role::Button, "Ask").is_some());
}

#[test]
fn a_card_expands_and_shrinks() {
    let open = Signal::new(false);
    let mut app = sized(ExpandableCard::new(
        "Cabin",
        "Four beds",
        open.clone(),
        || text("More"),
    ));
    assert!(!says(&app, "More"));
    app.click(Role::Button, "Cabin");
    app.settle();
    assert!(says(&app, "More") && open.get_untracked());
    app.click(Role::Button, "Cabin");
    app.settle();
    assert!(!says(&app, "More"));
}

#[test]
fn features_go_on_by_themselves_and_wait_for_the_pointer() {
    let features = ["One", "Two"].map(|name| Feature::new(name, "Text", text("Picture")));
    let mut app = sized(FeatureCarousel::new("Features", features).period(Duration::from_secs(1)));
    let chosen = |app: &Harness, name: &str| {
        let step = app.find(Role::Button, name);
        step.is_some_and(|step| step.state.selected)
    };
    assert!(chosen(&app, "One"));
    app.advance(Duration::from_millis(1100));
    assert!(chosen(&app, "Two"));
    app.click(Role::Button, "One");
    assert!(chosen(&app, "One"));
}

#[test]
fn prompts_are_searched_and_used() {
    let used = Rc::new(RefCell::new(String::new()));
    let last = used.clone();
    let prompts = [
        Prompt::new("Shorter", "Writing", "Half as long"),
        Prompt::new("Bug", "Code", "Find it"),
    ];
    let library = PromptLibrary::new(prompts).on_use(move |text| {
        *last.borrow_mut() = text.to_owned();
    });
    let mut app = sized(library);
    app.click(Role::Button, "Code");
    app.settle();
    assert!(!says(&app, "Shorter") && says(&app, "Bug"));
    app.click(Role::Button, "Use");
    assert_eq!(*used.borrow(), "Find it");
    app.click(Role::TextField, "Search prompts");
    app.text("half");
    app.settle();
    assert!(says(&app, "Nothing found"));
    app.click(Role::Button, "All");
    app.settle();
    assert!(says(&app, "Shorter") && !says(&app, "Bug"));
}

#[test]
fn an_introduction_goes_step_by_step() {
    let done = Signal::new(false);
    let open = Signal::new(true);
    let seen = done.clone();
    let steps = ["One", "Two"].map(|name| IntroStep::new(name, "Text"));
    let intro = IntroDisclosure::new("News", open.clone(), steps).on_done(move || {
        seen.set(true);
    });
    let mut app = sized(intro);
    app.settle();
    app.click(Role::Button, "Next");
    app.settle();
    assert!(says(&app, "Two") && says(&app, "Step 2 of 2"));
    app.click(Role::Button, "Done");
    app.settle();
    assert!(done.get_untracked() && !open.get_untracked());
}

#[test]
fn a_family_drawer_goes_to_a_view_and_back() {
    let drawer = FamilyDrawer::new("Wallet", Signal::new(true))
        .view(|views| {
            let views = views.clone();
            Button::new("First").on_press(move || views.show(1)).into()
        })
        .view(|_| text("Second"));
    let mut app = sized(drawer);
    app.settle();
    app.click(Role::Button, "First");
    app.settle();
    assert!(says(&app, "Second"));
    app.click(Role::Button, "Back");
    app.settle();
    assert!(says(&app, "First") && app.find(Role::Button, "Back").is_none());
}

#[test]
fn a_screen_fills_the_window_and_closes() {
    let open = Signal::new(false);
    let mut app = sized(ExpandableScreen::new("Book", open.clone(), || text("Talk")));
    app.click(Role::Button, "Book");
    app.settle();
    assert!(says(&app, "Talk"));
    app.key(Code::Escape);
    app.settle();
    assert!(!open.get_untracked() && !says(&app, "Talk"));
}

#[test]
fn a_timer_counts_down_holds_and_starts_over() {
    let ended = Signal::new(false);
    let end = ended.clone();
    let mut app = sized(HoldTimer::new("Tea", 2).on_end(move || {
        end.set(true);
    }));
    assert!(says(&app, "00:02"));
    app.click(Role::Button, "Start");
    app.advance(Duration::from_millis(1100));
    assert!(says(&app, "00:01"));
    app.click(Role::Button, "Hold");
    app.click(Role::Button, "Reset");
    assert!(says(&app, "00:02") && !ended.get_untracked());
    app.click(Role::Button, "Start");
    app.advance(Duration::from_millis(1100));
    app.advance(Duration::from_millis(1100));
    assert!(says(&app, "00:00") && ended.get_untracked());
}

#[test]
fn a_keyboard_hears_keys_and_clicks_once_it_has_focus() {
    let pressed = Rc::new(RefCell::new(Vec::new()));
    let list = pressed.clone();
    let mut app = sized(Keyboard::new("Keys").width(400.0).on_key(move |code| {
        list.borrow_mut().push(code);
    }));
    app.key(Code::KeyA);
    assert!(pressed.borrow().is_empty());
    let at = app
        .find(Role::Group, "Keys")
        .map(|node| center(node.bounds));
    app.click_at(at.unwrap_or(Offset::ZERO));
    assert_eq!(pressed.borrow().len(), 1);
    app.key(Code::KeyA);
    assert_eq!(pressed.borrow().last(), Some(&Code::KeyA));
}

#[test]
fn a_circuit_reads_what_is_joined() {
    let node = |name| CircuitNode::new(name, Offset::new(0.5, 0.5), SizedBox::shrink());
    let board = CircuitBoard::new("Board", [node("A"), node("B")], [[0, 1], [1, 7]]);
    let app = sized(board);
    let board = app.find(Role::Image, "Board");
    assert_eq!(
        board.and_then(|board| board.value.as_deref()),
        Some("A to B")
    );
}

#[test]
fn a_wizard_waits_for_a_step() {
    let (at, open) = (Signal::new(0), Signal::new(true));
    let (ready, done) = (Signal::new(false), Signal::new(false));
    let (is_ready, finish) = (ready.clone(), done.clone());
    let steps = [
        WizardStep::new("First", || text("One")).ready(move || is_ready.get()),
        WizardStep::new("Second", || text("Two")),
    ];
    let wizard = Wizard::new("Setup", at.clone(), open.clone(), steps).on_done(move || {
        finish.set(true);
    });
    let mut app = sized(wizard);
    app.click(Role::Button, "Next");
    app.click(Role::Tab, "Second");
    assert_eq!(at.get(), 0);
    ready.set(true);
    app.settle();
    app.click(Role::Button, "Next");
    app.settle();
    assert!(says(&app, "Two"));
    app.click(Role::Button, "Finish");
    app.settle();
    assert!(done.get());
    assert!(!open.get());
    app.click(Role::Tab, "First");
    app.settle();
    assert!(says(&app, "One"));
}

#[test]
fn onboarding_goes_page_by_page() {
    let chosen = Signal::new(Vec::new());
    let (answers, done) = (chosen.clone(), Signal::new(false));
    let finish = done.clone();
    let pages = [
        OnboardingPage::new("Welcome", "Hello", || text("Picture")),
        OnboardingPage::new("Likes", "Choose", move || {
            choices("Likes", ["Tea", "Milk"], &answers)
        }),
    ];
    let mut app = sized(Onboarding::new(Signal::new(0), pages).on_done(move || {
        finish.set(true);
    }));
    app.click(Role::Button, "Continue");
    app.settle();
    app.click(Role::Checkbox, "Milk");
    assert_eq!(chosen.get(), [1]);
    app.click(Role::Checkbox, "Milk");
    assert!(chosen.get().is_empty());
    app.click(Role::Button, "Get started");
    assert!(done.get());
}

#[test]
fn instructions_are_found_and_switched() {
    let all = vec![
        Instruction::new("Short", "Few words").on(),
        Instruction::new("Metric", "Use meters"),
    ];
    let all = Signal::new(all);
    let mut app = sized(Instructions::new(all.clone()));
    app.click(Role::Button, "Instructions (1)");
    app.settle();
    app.text("meters");
    app.settle();
    assert!(app.find(Role::Checkbox, "Short").is_none());
    app.click(Role::Checkbox, "Metric");
    assert!(all.get().iter().all(|one| one.on));
}
