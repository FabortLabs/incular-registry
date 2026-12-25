//! The behaviour of the blocks.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    blocks::{
        account_page::{AccountPage, AccountPanel, AccountStatus},
        app_shell::AppShell,
        chart_card::ChartCard,
        code_form::CodeForm,
        inbox::{Inbox, Mail},
        login_form::{Login, LoginForm, is_address},
        settings_dialog::{SettingsDialog, SettingsPage},
        signup_form::{Signup, SignupForm},
        stat_cards::StatCards,
    },
    diceui::stat::Stat,
    sidebar::{Sidebar, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection},
    theme::Theme,
};
use std::{cell::RefCell, collections::BTreeSet, rc::Rc, time::Duration};

fn sent<T: Clone + 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(&T) + 'static) {
    let sent = Rc::new(RefCell::new(Vec::new()));
    let sink = sent.clone();
    (sent, move |value: &T| sink.borrow_mut().push(value.clone()))
}

fn page(size: [u16; 2], page: impl Into<Widget>) -> Harness {
    Harness::sized(Theme::light(), size, page)
}

/// What a field says about itself, such as an error.
fn told<'a>(app: &'a Harness, label: &str) -> Option<&'a str> {
    app.node(Role::TextField, label).description.as_deref()
}

fn fill(app: &mut Harness, label: &str, text: &str) {
    app.click(Role::TextField, label);
    app.select_all();
    app.text(text);
}

#[test]
fn a_login_needs_an_address_and_a_password() {
    let (sent, submit) = sent();
    let form = LoginForm::new("Welcome").on_submit(submit);
    let mut app = page([900, 700], AccountPage::new(form));
    app.click(Role::Button, "Log in");
    assert!(sent.borrow().is_empty());
    assert_eq!(app.focused(), Some("Email"));
    assert_eq!(told(&app, "Password"), Some("Enter your password."));
    fill(&mut app, "Email", " ada@example.com ");
    app.click(Role::Button, "Log in");
    assert_eq!(app.focused(), Some("Password"));
    app.text("secret");
    app.key(Code::Enter);
    let login = Login {
        email: "ada@example.com".into(),
        password: "secret".into(),
    };
    assert_eq!(*sent.borrow(), [login]);
    assert_eq!(told(&app, "Password"), None);
}

#[test]
fn a_login_can_ask_for_the_address_only() {
    let (sent, submit) = sent();
    let form = LoginForm::new("Welcome").email_only().on_submit(submit);
    let mut app = page([900, 700], AccountPage::new(form));
    assert!(app.find(Role::TextField, "Password").is_none());
    fill(&mut app, "Email", "ada@example.com");
    app.click(Role::Button, "Continue");
    assert_eq!(sent.borrow().len(), 1);
}

#[test]
fn a_form_waits_for_the_app() {
    let status = Signal::new(AccountStatus::Ready);
    let (sent, submit) = sent::<Login>();
    let form = LoginForm::new("Welcome")
        .email_only()
        .status(status.clone())
        .on_submit(submit);
    let mut app = page([900, 700], AccountPage::new(form));
    status.set(AccountStatus::Busy);
    app.settle();
    let button = app.node(Role::Button, "Logging in\u{2026}");
    assert!(!button.state.enabled);
    status.set(AccountStatus::Failed("No such account.".into()));
    app.settle();
    assert!(app.dump().contains("No such account."));
    assert!(sent.borrow().is_empty());
}

#[test]
fn addresses_are_told_from_other_text() {
    for good in ["a@b.c", "ada.l+x@mail.example.com", "ada@localhost"] {
        assert!(is_address(good), "{good}");
    }
    for bad in [
        "",
        "ada",
        "@example.com",
        "ada@",
        "a b@example.com",
        "a@b@c.de",
    ] {
        assert!(!is_address(bad), "{bad}");
    }
}

#[test]
fn a_new_account_needs_the_same_password_twice() {
    let (sent, submit) = sent();
    let form = SignupForm::new("Join").on_submit(submit);
    let mut app = page([900, 900], AccountPage::new(form));
    fill(&mut app, "Full name", "Ada");
    fill(&mut app, "Email", "ada@example.com");
    fill(&mut app, "Password", "short");
    app.click(Role::Button, "Create account");
    assert_eq!(app.focused(), Some("Password"));
    fill(&mut app, "Password", "long enough");
    fill(&mut app, "The password again", "long enoug");
    app.click(Role::Button, "Create account");
    assert_eq!(app.focused(), Some("The password again"));
    let again = told(&app, "The password again");
    assert_eq!(again, Some("This is not the same password."));
    assert!(sent.borrow().is_empty());
    app.select_all();
    app.text("long enough");
    app.key(Code::Enter);
    let signup = Signup {
        name: "Ada".into(),
        email: "ada@example.com".into(),
        password: "long enough".into(),
    };
    assert_eq!(*sent.borrow(), [signup]);
}

#[test]
fn a_code_goes_out_with_its_last_digit() {
    let codes = Rc::new(RefCell::new(Vec::new()));
    let sink = codes.clone();
    let form = CodeForm::new("Code")
        .length(4)
        .on_submit(move |code| sink.borrow_mut().push(code.to_owned()));
    let mut app = page([900, 700], AccountPage::new(form));
    app.click(Role::Button, "Go on");
    assert!(app.dump().contains("The code has 4 digits."));
    app.click(Role::TextField, "Code");
    app.text("1234");
    assert_eq!(*codes.borrow(), ["1234"]);
    assert!(!app.dump().contains("The code has 4 digits."));
}

#[test]
fn another_code_takes_some_time() {
    let asked = Signal::new(0);
    let count = asked.clone();
    let form = CodeForm::new("Code").on_resend(3, move || count.update(|asked| *asked += 1));
    let mut app = page([900, 700], AccountPage::new(form));
    let wait = |app: &mut Harness| {
        for _ in 0..80 {
            app.advance(Duration::from_millis(50));
        }
    };
    assert!(app.find(Role::Link, "Send another code").is_none());
    wait(&mut app);
    app.click(Role::Link, "Send another code");
    assert_eq!(asked.get_untracked(), 1);
    assert!(app.find(Role::Link, "Send another code").is_none());
    wait(&mut app);
    assert!(app.find(Role::Link, "Send another code").is_some());
}

#[test]
fn pictures_go_away_in_a_narrow_window() {
    let form = LoginForm::new("Welcome").panel(AccountPanel::Picture(SizedBox::expand().into()));
    for (width, field) in [(1000, 332.0), (400, 300.0)] {
        let app = page([width, 700], AccountPage::new(form.clone()));
        let shown = app.node(Role::TextField, "Email").bounds.size.width;
        assert!((shown - field).abs() < 4.0, "{width}: {shown}");
    }
}

fn sidebar() -> Sidebar {
    Sidebar::new("Main", [SidebarSection::new([SidebarItem::new("Home")])])
}

#[test]
fn a_shell_has_two_sidebars_with_a_button_each() {
    let (main, aside) = (SidebarState::new(true), SidebarState::new(false));
    let about = || Sidebar::new("About", [SidebarSection::new([SidebarItem::new("Facts")])]);
    let shell = AppShell::new(main.clone(), sidebar, Text::new("Page")).aside(aside.clone(), about);
    let mut app = page([1200, 700], shell);
    let buttons: Vec<Rect> = app
        .nodes()
        .filter(|node| node.label.as_deref() == Some("Toggle the sidebar"))
        .map(|node| node.bounds)
        .collect();
    let [first, second] = buttons.as_slice() else {
        panic!("{buttons:?}");
    };
    app.click_at(crate::support::center(*second));
    assert!(main.is_open() && aside.is_open());
    assert!(app.find(Role::Navigation, "About").is_some());
    app.click_at(crate::support::center(*first));
    assert!(!main.is_open() && aside.is_open());
}

fn mails() -> [Mail; 3] {
    let mail = |from: &str, subject: &str, unread| Mail {
        from: from.into(),
        subject: subject.into(),
        date: "9:34".into(),
        start: "Hello".into(),
        unread,
    };
    [
        mail("Grace", "Plans", true),
        mail("Alan", "Layout", false),
        mail("Katherine", "Numbers", false),
    ]
}

fn inbox(width: u16) -> (Harness, Signal<Option<usize>>) {
    let selected = Signal::new(None);
    let message = |index| Text::new(format!("Message {index}")).into();
    let inbox = Inbox::new("Inbox", mails(), selected.clone(), message);
    (page([width, 600], inbox), selected)
}

const ALAN: &str = "Alan, Layout, 9:34";
const GRACE: &str = "Grace, Plans, 9:34, unread";

#[test]
fn an_inbox_finds_and_opens_messages() {
    let (mut app, selected) = inbox(1000);
    assert!(app.dump().contains("Nothing is open"));
    app.click(Role::Button, ALAN);
    assert_eq!(selected.get_untracked(), Some(1));
    assert!(app.dump().contains("Message 1"));
    fill(&mut app, "Search the messages", "PLANS");
    assert!(app.find(Role::Button, GRACE).is_some());
    assert!(app.find(Role::Button, ALAN).is_none());
    fill(&mut app, "Search the messages", "layout");
    app.click(Role::Switch, "Unread");
    assert!(app.dump().contains("Nothing here"));
}

#[test]
fn a_narrow_inbox_shows_one_thing() {
    let (mut app, selected) = inbox(400);
    app.click(Role::Button, GRACE);
    assert!(app.dump().contains("Message 0"));
    assert!(app.find(Role::Button, GRACE).is_none());
    app.click(Role::Button, "Inbox");
    assert_eq!(selected.get_untracked(), None);
    assert!(app.find(Role::Button, GRACE).is_some());
}

#[test]
fn settings_have_pages() {
    for (width, wide) in [(1000, true), (400, false)] {
        let open = Signal::new(true);
        let pages = ["General", "Privacy"].map(|name| {
            SettingsPage::new(
                name,
                |_| SizedBox::shrink().into(),
                move || Text::new(format!("About {name}")).into(),
            )
        });
        let mut app = page([width, 600], SettingsDialog::new(open.clone(), pages));
        app.settle();
        assert!(app.dump().contains("About General"), "{}", app.dump());
        if wide {
            app.click(Role::Link, "Privacy");
            assert!(app.dump().contains("About Privacy"));
        } else {
            assert!(app.find(Role::Link, "Privacy").is_none());
        }
        app.click(Role::Button, "Close");
        assert!(!open.get_untracked());
    }
}

#[test]
fn a_chart_card_goes_further_back() {
    let card = ChartCard::new("Visitors", [(4, "Month"), (1, "Week")], |weeks| {
        Text::new(format!("{weeks} shown")).into()
    });
    let mut app = page([900, 600], Center::new(card));
    assert!(app.dump().contains("4 shown"));
    app.click(Role::Button, "Week");
    assert!(app.dump().contains("1 shown"));
}

#[test]
fn stat_cards_take_as_many_columns_as_fit() {
    for (width, rows) in [(1000, 1), (500, 2), (300, 4)] {
        let stats = ["A", "B", "C", "D"].map(|name| Stat::new(name, "1"));
        let app = page([width, 900], Center::new(StatCards::new(stats)));
        let tops: BTreeSet<u32> = app
            .nodes()
            .filter(|node| node.role == Role::Group)
            .map(|node| node.bounds.origin.y.to_bits())
            .collect();
        assert_eq!(tops.len(), rows, "{width}: {}", app.dump());
    }
}
