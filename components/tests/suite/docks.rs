//! Kokonut UI's account menu and tool dock, used with the pointer and the
//! keyboard.

use crate::support::Harness;
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    kokonutui::{
        account_menu::{Account, AccountMenu, Presence},
        tool_dock::{DockEdge, DockTool, ToolDock},
    },
    theme::Theme,
    theme_switcher::ThemeChoice,
};
use std::{cell::Cell, rc::Rc};

struct Menu {
    harness: Harness,
    current: Signal<usize>,
    presence: Signal<Presence>,
    theme: Signal<ThemeChoice>,
    settings: Rc<Cell<u32>>,
    signed_out: Rc<Cell<bool>>,
}

fn menu() -> Menu {
    let (current, presence) = (Signal::new(0), Signal::new(Presence::Online));
    let theme = Signal::new(ThemeChoice::System);
    let (settings, signed_out) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(false)));
    let (opened, out) = (settings.clone(), signed_out.clone());
    let accounts = [
        Account::new("Maya", "maya@northside.com").plan("Pro"),
        Account::new("Sam", "sam@northside.com"),
    ];
    let menu = AccountMenu::new(
        accounts,
        current.clone(),
        presence.clone(),
        theme.clone(),
        move || out.set(true),
    )
    .item("Settings", "Ctrl ,", move || opened.set(opened.get() + 1));
    let top = Align::new(Alignment::TOP_CENTER, menu);
    let mut harness = Harness::new(Theme::light(), top);
    harness.click(Role::Button, "Account: Maya");
    harness.settle();
    Menu {
        harness,
        current,
        presence,
        theme,
        settings,
        signed_out,
    }
}

#[test]
fn the_account_menu_sets_the_status_and_the_theme_and_closes_for_an_item() {
    let mut menu = menu();
    menu.harness.click(Role::Radio, "Away");
    menu.harness.click(Role::Radio, "Dark");
    assert_eq!(menu.presence.get_untracked(), Presence::Away);
    assert_eq!(menu.theme.get_untracked(), ThemeChoice::Dark);
    menu.harness.settle();
    menu.harness.click(Role::Button, "Settings");
    menu.harness.settle();
    assert_eq!(menu.settings.get(), 1);
    assert!(menu.harness.find(Role::Button, "Settings").is_none());
    assert!(!menu.signed_out.get());
}

#[test]
fn the_account_menu_changes_accounts_and_goes_back_with_escape() {
    let mut menu = menu();
    menu.harness.click(Role::Button, "Switch account");
    menu.harness.settle();
    menu.harness.click(Role::Radio, "Sam");
    menu.harness.settle();
    assert_eq!(menu.current.get_untracked(), 1);
    menu.harness.click(Role::Button, "Switch account");
    menu.harness.settle();
    menu.harness.key(Code::Escape);
    menu.harness.settle();
    assert!(menu.harness.find(Role::Button, "Settings").is_some());
    menu.harness.key(Code::Escape);
    menu.harness.settle();
    assert!(menu.harness.find(Role::Button, "Settings").is_none());
}

fn dock() -> (Harness, Signal<String>, Signal<DockEdge>) {
    let (picked, edge) = (
        Signal::new("Select".to_owned()),
        Signal::new(DockEdge::Bottom),
    );
    let tool = |name: &str| DockTool::new(name, |_| SizedBox::shrink().into());
    let dock = ToolDock::new("Tools", picked.clone(), edge.clone(), SizedBox::shrink())
        .tool(tool("Select").key(Code::KeyV, "V"))
        .group([
            tool("Square").key(Code::KeyR, "R"),
            tool("Circle").key(Code::KeyO, "O"),
        ])
        .tool(tool("Pen").key(Code::KeyP, "P"));
    let area = SizedBox::new().width(400.0).height(300.0).child(dock);
    (Harness::new(Theme::light(), area), picked, edge)
}

#[test]
fn a_tool_is_picked_with_a_click_or_its_key() {
    let (mut harness, picked, _) = dock();
    harness.click(Role::Button, "Pen");
    assert_eq!(picked.get_untracked(), "Pen");
    harness.key(Code::KeyO);
    assert_eq!(picked.get_untracked(), "Circle");
    harness.settle();
    // The group now shows that one, and a click opens the others.
    harness.click(Role::Button, "Circle");
    harness.settle();
    harness.click(Role::Radio, "Square");
    harness.settle();
    assert_eq!(picked.get_untracked(), "Square");
    assert!(harness.find(Role::Button, "Square").is_some());
}

#[test]
fn the_dock_moves_with_its_grip_and_its_arrow_keys_follow() {
    let (mut harness, picked, edge) = dock();
    harness.click(Role::Button, "Move the toolbar");
    assert_eq!(edge.get_untracked(), DockEdge::Left);
    harness.settle();
    harness.key(Code::ArrowDown);
    harness.key(Code::ArrowDown);
    harness.key(Code::ArrowDown);
    harness.key(Code::Enter);
    assert_eq!(picked.get_untracked(), "Pen");
}

#[test]
fn a_dropped_dock_goes_to_the_nearest_edge() {
    let canvas = Size::new(400.0, 300.0);
    let near = |x, y| DockEdge::nearest(Offset::new(x, y), canvas);
    assert_eq!(near(200.0, 20.0), DockEdge::Top);
    assert_eq!(near(380.0, 150.0), DockEdge::Right);
    assert_eq!(near(30.0, 150.0), DockEdge::Left);
    assert_eq!(near(200.0, 290.0), DockEdge::Bottom);
}
