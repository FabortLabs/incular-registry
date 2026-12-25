//! Dialogs, sheets, menus and other parts that float, scroll or move.

use crate::support::{Harness, center};
use incular::{prelude::*, semantics::Role};
use incular_registry_components::ui::{
    alert_dialog::AlertDialog,
    button::Button,
    carousel::Carousel,
    context_menu::ContextMenu,
    drawer::Drawer,
    file_tree::{FileTree, TreeNode},
    hover_card::HoverCard,
    image_zoom::ImageZoom,
    input::Input,
    menu::MenuItem,
    menubar::{Menubar, MenubarMenu},
    navigation_menu::{NavigationItem, NavigationLink, NavigationMenu},
    resizable::{Resizable, limit},
    scroll_area::ScrollArea,
    sheet::{Sheet, SheetSide},
    sonner::{Toast, ToastHandle, Toaster},
    theme::Theme,
};
use std::{cell::RefCell, rc::Rc, time::Duration};

fn show(content: impl Into<Widget>) -> Harness {
    Harness::new(Theme::light(), content)
}

/// Collects what callbacks report.
fn log<T: 'static>() -> (Rc<RefCell<Vec<T>>>, impl Fn(T) + Clone + 'static) {
    let log = Rc::new(RefCell::new(Vec::new()));
    let sink = log.clone();
    (log, move |value| sink.borrow_mut().push(value))
}

/// A button that opens `overlay` by setting `open`.
fn opener(open: &Signal<bool>, overlay: impl Into<Widget>) -> Row {
    let open = open.clone();
    Row::new([
        Button::new("Open")
            .on_press(move || {
                open.set(true);
            })
            .into(),
        overlay.into(),
    ])
    .main_axis_size(MainAxisSize::Min)
}

#[test]
fn an_alert_dialog_must_be_answered() {
    let open = Signal::new(false);
    let (answers, record) = log();
    let cancelled = record.clone();
    let alert = AlertDialog::new("Delete?", "For good.", open.clone(), move || record(true))
        .confirm("Delete")
        .on_cancel(move || cancelled(false));
    let mut app = show(opener(&open, alert));
    app.click(Role::Button, "Open");
    assert!(app.find(Role::AlertDialog, "Delete?").is_some());
    assert_eq!(app.focused(), Some("Cancel"));
    app.click_at(Offset::new(4.0, 4.0));
    assert!(open.get(), "a click outside is not an answer");
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Delete"));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Cancel"), "focus stays inside");
    app.key(Code::Escape);
    assert!(!open.get());
    assert_eq!(app.focused(), Some("Open"));
    app.key(Code::Enter);
    app.click(Role::Button, "Delete");
    assert!(!open.get());
    assert_eq!(*answers.borrow(), [false, true]);
}

#[test]
fn a_sheet_covers_its_edge_and_closes() {
    let edges = [
        (SheetSide::Start, Offset::new(0.0, 0.0)),
        (SheetSide::End, Offset::new(440.0, 0.0)),
        (SheetSide::Top, Offset::new(0.0, 0.0)),
        (SheetSide::Bottom, Offset::new(0.0, 280.0)),
    ];
    for (side, origin) in edges {
        let open = Signal::new(false);
        let sheet = Sheet::new("Details", open.clone(), |_| Button::new("Inside").into())
            .side(side)
            .extent(200.0);
        let mut app = show(opener(&open, sheet));
        app.click(Role::Button, "Open");
        assert_eq!(app.node(Role::Dialog, "Details").bounds.origin, origin);
        assert_eq!(app.focused(), Some("Inside"));
        app.key(Code::Escape);
        assert!(!open.get());
        assert_eq!(app.focused(), Some("Open"));
        app.click(Role::Button, "Open");
        app.click(Role::Button, "Close");
        assert!(!open.get());
        app.click(Role::Button, "Open");
        app.click_at(Offset::new(320.0, 240.0));
        assert!(!open.get(), "a click on the page closes it");
    }
}

#[test]
fn a_drawer_closes_when_dragged_far_enough() {
    let open = Signal::new(true);
    let drawer = Drawer::new("Goal", open.clone(), |_| Button::new("Inside").into());
    let mut app = show(opener(&open, drawer));
    assert_eq!(app.focused(), Some("Inside"));
    let handle = center(app.node(Role::Button, "Close").bounds);
    app.drag(handle, Offset::new(handle.x, handle.y + 40.0));
    assert!(open.get());
    let back = center(app.node(Role::Button, "Close").bounds);
    assert_eq!(back, handle, "it goes back up");
    app.drag(handle, Offset::new(handle.x, handle.y + 140.0));
    assert!(!open.get());
    open.set(true);
    app.settle();
    app.click(Role::Button, "Close");
    assert!(!open.get());
}

#[test]
fn a_hover_card_shows_by_pointer_and_focus() {
    let card = HoverCard::new("About Ada", Button::new("Ada"), |_| {
        Button::new("In the card").into()
    });
    let mut app = show(card);
    let ada = app.node(Role::Button, "Ada").bounds;
    app.hover_at(center(ada));
    let inside = center(app.node(Role::Button, "In the card").bounds);
    app.hover_at(inside);
    assert!(
        app.find(Role::Button, "In the card").is_some(),
        "it stays while the pointer is on it"
    );
    app.hover_at(Offset::new(4.0, 4.0));
    assert!(app.find(Role::Button, "In the card").is_none());
    app.key(Code::Tab);
    assert!(app.find(Role::Button, "In the card").is_some());
}

fn photo_menu(record: impl Fn(&'static str) + Clone + 'static) -> ContextMenu {
    let item = |label: &'static str| {
        let record = record.clone();
        MenuItem::new(label, move || record(label))
    };
    ContextMenu::new(
        "Photo",
        Container::new().width(200.0).height(200.0),
        [item("Copy"), item("Delete")],
    )
}

#[test]
fn a_context_menu_opens_at_the_pointer() {
    let (chosen, record) = log();
    let mut app = show(photo_menu(record));
    let at = center(app.node(Role::Group, "Photo").bounds);
    app.click_at(at);
    assert!(app.find(Role::MenuItem, "Copy").is_none());
    app.right_click_at(at);
    let item = app.node(Role::MenuItem, "Copy").bounds;
    assert!((item.origin.x - at.x).abs() < 10.0 && (item.origin.y - at.y).abs() < 10.0);
    app.click(Role::MenuItem, "Copy");
    assert_eq!(*chosen.borrow(), ["Copy"]);
    assert!(app.find(Role::MenuItem, "Copy").is_none());
}

fn shift_f10(app: &mut Harness) {
    let event = InputEvent::Key(KeyboardEvent {
        state: KeyState::Down,
        code: Code::F10,
        modifiers: Modifiers::SHIFT,
        ..KeyboardEvent::default()
    });
    let _ = app
        .runtime
        .handle_input_at(event, std::time::Instant::now());
    app.settle();
}

#[test]
fn a_context_menu_works_by_keyboard() {
    let (chosen, record) = log();
    let mut app = show(photo_menu(record));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("Photo"));
    app.key(Code::ContextMenu);
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert_eq!(*chosen.borrow(), ["Delete"]);
    shift_f10(&mut app);
    assert!(app.find(Role::MenuItem, "Copy").is_some());
    app.key(Code::Escape);
    assert!(app.find(Role::MenuItem, "Copy").is_none());
    assert_eq!(app.focused(), Some("Photo"));
}

#[test]
fn arrows_move_between_the_menus_of_a_menubar() {
    let (chosen, record) = log();
    let item = |label: &'static str| {
        let record = record.clone();
        MenuItem::new(label, move || record(label))
    };
    let mut app = show(Menubar::new(
        "Main",
        [
            MenubarMenu::new("File", [item("Print")]),
            MenubarMenu::new("Edit", [item("Undo"), item("Redo")]),
        ],
    ));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("File"));
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("Edit"));
    assert!(app.find(Role::MenuItem, "Undo").is_none());
    app.key(Code::ArrowRight);
    app.key(Code::ArrowDown);
    assert!(app.find(Role::MenuItem, "Print").is_some());
    app.key(Code::ArrowRight);
    assert!(app.find(Role::MenuItem, "Print").is_none());
    app.key(Code::ArrowDown);
    app.key(Code::Enter);
    assert_eq!(*chosen.borrow(), ["Redo"]);
    app.click(Role::MenuItem, "File");
    app.click(Role::MenuItem, "Print");
    assert_eq!(*chosen.borrow(), ["Redo", "Print"]);
}

#[test]
fn a_navigation_menu_opens_pages_and_panels() {
    let (opened, record) = log();
    let (home, editor) = (record.clone(), record);
    let mut app = show(NavigationMenu::new(
        "Main",
        [
            NavigationItem::link("Home", move || home("Home")),
            NavigationItem::panel(
                "Products",
                [NavigationLink::new("Editor", "Write.", move || {
                    editor("Editor");
                })],
            ),
        ],
    ));
    app.click(Role::Link, "Home");
    app.key(Code::Tab);
    app.key(Code::Enter);
    assert_eq!(app.focused(), Some("Editor"));
    app.key(Code::Escape);
    assert!(app.find(Role::Link, "Editor").is_none());
    assert_eq!(app.focused(), Some("Products"));
    app.key(Code::Enter);
    app.key(Code::Enter);
    assert_eq!(*opened.borrow(), ["Home", "Editor"]);
    assert!(app.find(Role::Link, "Editor").is_none());
}

fn has_text(app: &Harness, text: &str) -> bool {
    app.nodes().any(|node| {
        node.label
            .as_deref()
            .is_some_and(|label| label.contains(text))
    })
}

#[test]
fn toasts_go_away_unless_hovered() {
    let toasts = ToastHandle::new();
    let page = SizedBox::expand();
    let mut app = Harness::sized(
        Theme::light(),
        [640, 480],
        Toaster::new(toasts.clone(), page),
    );
    let wait = |app: &mut Harness, seconds: u64| {
        for _ in 0..seconds * 10 {
            app.advance(Duration::from_millis(100));
        }
    };
    let toast = |title: &str| Toast::new(title).duration(Some(Duration::from_secs(3)));
    toasts.show(toast("Saved"));
    app.settle();
    assert!(has_text(&app, "Saved"));
    wait(&mut app, 4);
    assert!(!has_text(&app, "Saved"));

    toasts.show(toast("Sent"));
    toasts.show(Toast::new("Kept").duration(None));
    app.settle();
    let close = app.node(Role::Button, "Close").bounds;
    app.move_to(center(close));
    wait(&mut app, 5);
    assert!(has_text(&app, "Sent"), "the pointer holds it");
    app.move_to(Offset::new(4.0, 4.0));
    wait(&mut app, 5);
    assert!(!has_text(&app, "Sent"));
    assert!(has_text(&app, "Kept"));
    app.click(Role::Button, "Close");
    assert!(!has_text(&app, "Kept"));
}

#[test]
fn a_toast_stays_as_long_with_less_motion() {
    let toasts = ToastHandle::new();
    let toaster = Toaster::new(toasts.clone(), SizedBox::expand());
    let mut app = Harness::sized(Theme::light(), [640, 480], toaster);
    app.reduce_motion();
    toasts.show(Toast::new("Saved").duration(Some(Duration::from_secs(3))));
    app.settle();
    for _ in 0..20 {
        app.advance(Duration::from_millis(100));
    }
    assert!(has_text(&app, "Saved"));
    for _ in 0..10 {
        app.advance(Duration::from_millis(100));
    }
    assert!(!has_text(&app, "Saved"));
}

#[test]
fn a_toast_action_runs_and_closes_it() {
    let (undone, record) = log();
    let toasts = ToastHandle::new();
    let page = SizedBox::expand();
    let mut app = Harness::sized(
        Theme::light(),
        [640, 480],
        Toaster::new(toasts.clone(), page),
    );
    toasts.show(Toast::new("Deleted").action("Undo", move || record(())));
    app.settle();
    app.click(Role::Button, "Undo");
    assert_eq!(undone.borrow().len(), 1);
    assert!(!has_text(&app, "Deleted"));
}

#[test]
fn an_image_opens_large_and_closes() {
    let picture = || Container::new().color(Color::rgba(0, 90, 0, 255));
    let mut app = show(ImageZoom::new(
        "hills",
        2.0,
        picture().width(100.0).height(50.0),
        move |_| picture().into(),
    ));
    app.click(Role::Button, "Enlarge hills");
    let size = app.node(Role::Image, "hills").bounds.size;
    assert_eq!((size.width, size.height), (576.0, 288.0));
    app.key(Code::Escape);
    assert!(app.find(Role::Image, "hills").is_none());
    assert_eq!(app.focused(), Some("Enlarge hills"));
}

#[test]
fn a_resizable_handle_keeps_both_minimums() {
    assert_eq!(limit(0.5, 200.0, [50.0, 20.0]), 0.5);
    assert_eq!(limit(0.0, 200.0, [50.0, 20.0]), 0.25);
    assert_eq!(limit(1.0, 200.0, [50.0, 20.0]), 0.9);
    assert_eq!(limit(0.9, 50.0, [75.0, 25.0]), 0.75, "there is no room");
}

#[test]
fn a_resizable_moves_by_pointer_keys_and_screen_reader() {
    for vertical in [false, true] {
        let fraction = Signal::new(0.5);
        let (changes, record) = log();
        let mut panes = Resizable::new(
            "Split",
            fraction.clone(),
            SizedBox::shrink(),
            SizedBox::shrink(),
        )
        .minimum(40.0, 40.0)
        .on_change(record);
        if vertical {
            panes = panes.vertical();
        }
        // The panes share 400 pixels.
        let mut app = show(Container::new().width(424.0).height(424.0).child(panes));
        let handle = center(app.node(Role::Slider, "Split").bounds);
        let (dx, dy) = if vertical { (0.0, 100.0) } else { (100.0, 0.0) };
        app.drag(handle, Offset::new(handle.x + dx, handle.y + dy));
        assert!((fraction.get() - 0.75).abs() < 0.06, "{}", fraction.get());
        app.key(Code::Tab);
        app.key(Code::Home);
        assert!((fraction.get() - 0.1).abs() < 0.001);
        app.key(if vertical {
            Code::ArrowDown
        } else {
            Code::ArrowRight
        });
        assert!((fraction.get() - 0.15).abs() < 0.001);
        app.key(Code::End);
        assert!((fraction.get() - 0.9).abs() < 0.001);
        let reported = changes.borrow().len();
        app.key(Code::End);
        assert_eq!(changes.borrow().len(), reported, "nothing changed");
    }
}

#[test]
fn a_carousel_shows_one_slide_at_a_time() {
    let current = Signal::new(0);
    let slide = |label: &'static str| {
        move |_: &incular::widgets::BuildContext<'_>| Button::new(label).into()
    };
    let mut app = show(
        Carousel::new("Tour", current.clone())
            .slide(slide("One"))
            .slide(slide("Two"))
            .slide(slide("Three")),
    );
    assert!(app.find(Role::Button, "Two").is_none());
    assert!(!app.node(Role::Button, "Previous slide").state.enabled);
    app.click(Role::Button, "Next slide");
    assert!(app.find(Role::Button, "One").is_none());
    assert!(app.find(Role::Button, "Two").is_some());
    app.key(Code::ArrowRight);
    app.key(Code::ArrowRight);
    assert_eq!(current.get(), 2, "it stops at the end");
    app.click(Role::Button, "Slide 1");
    assert_eq!(current.get(), 0);
    assert!(app.node(Role::Group, "Slide 1 of 3").bounds.size.width > 0.0);
}

#[test]
fn a_scroll_area_scrolls_by_dragging_its_bar() {
    let controller = ScrollController::new();
    let tall = Container::new().width(100.0).height(1000.0);
    let area = ScrollArea::new(tall)
        .controller(controller.clone())
        .always_visible();
    let mut app = Harness::sized(Theme::light(), [200, 200], area);
    app.drag(Offset::new(194.0, 10.0), Offset::new(194.0, 60.0));
    assert!(controller.offset() > 200.0, "{}", controller.offset());
}

#[test]
fn a_file_tree_moves_opens_and_selects_by_keyboard() {
    let (selected, record) = log();
    let tree = FileTree::new(
        "Files",
        [
            TreeNode::folder("src", [TreeNode::file("main.rs")]),
            TreeNode::file("README"),
        ],
        Signal::new([].into()),
        Signal::new(None),
    )
    .on_select(move |path| record(path.to_owned()));
    let mut app = show(Container::new().width(200.0).child(tree));
    app.key(Code::Tab);
    assert_eq!(app.focused(), Some("src"));
    assert!(app.find(Role::ListItem, "main.rs").is_none());
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("src"), "Right opens it first");
    assert_eq!(app.node(Role::ListItem, "src").state.expanded, Some(true));
    app.key(Code::ArrowRight);
    assert_eq!(app.focused(), Some("main.rs"));
    app.key(Code::Enter);
    app.key(Code::ArrowDown);
    assert_eq!(app.focused(), Some("README"));
    app.key(Code::ArrowUp);
    app.key(Code::ArrowLeft);
    assert_eq!(app.focused(), Some("src"), "Left goes to the parent");
    app.key(Code::ArrowLeft);
    assert!(app.find(Role::ListItem, "main.rs").is_none());
    app.click(Role::ListItem, "src");
    assert!(app.find(Role::ListItem, "main.rs").is_some());
    assert_eq!(*selected.borrow(), ["src/main.rs", "src"]);
}

#[test]
fn a_sheet_starts_in_its_first_field() {
    let open = Signal::new(false);
    let sheet = Sheet::new("Profile", open.clone(), |_| {
        Input::new("Name", TextEditingController::new()).into()
    })
    .actions(|| vec![Button::new("Save").into()]);
    let mut app = show(opener(&open, sheet));
    app.click(Role::Button, "Open");
    assert_eq!(app.focused(), Some("Name"), "not the footer or Close");
}
