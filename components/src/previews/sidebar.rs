use crate::ui::{
    avatar::Avatar,
    icons::lucide,
    menu::{MenuEntry, MenuItem},
    sidebar::{
        Sidebar, SidebarCollapse, SidebarLayout, SidebarSide, SidebarState, SidebarVariant,
        sidebar_trigger,
    },
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme,
    vector::{Vector, vector},
};
use incular::prelude::*;

fn item(label: &str, icon: Vector) -> SidebarItem {
    SidebarItem::new(label).icon(move |color| vector(icon, 16.0, color))
}

/// A page with the button that opens and closes the sidebar.
fn page(state: &SidebarState, title: &'static str) -> Widget {
    let trigger = sidebar_trigger(state);
    Builder::new(move |context| {
        let theme = Theme::of(context);
        let title = Text::new(title).style(Theme::title(theme.foreground));
        let bar = Row::new([trigger.clone().into(), Widget::from(title)]).spacing(8.0);
        Align::new(
            AlignmentDirectional::TOP_START,
            Padding::new(EdgeInsets::all(12.0), bar),
        )
        .into()
    })
    .into()
}

fn framed(content: impl Into<Widget>) -> Widget {
    let content = content.into();
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .height(420.0)
            .decoration(BoxDecoration::new().border(Border::new(1.0, theme.border)))
            .child(content.clone())
            .into()
    })
    .into()
}

pub fn preview() -> Widget {
    let state = SidebarState::new(true);
    let (current, library) = (Signal::new("Home"), Signal::new(true));
    let page = page(&state, "Home");
    let sidebar = move || {
        let place = |label: &'static str, icon| {
            let signal = current.clone();
            item(label, icon)
                .active(current.get() == label)
                .on_press(move || {
                    signal.set(label);
                })
        };
        let library = place("Library", lucide::BOOK_OPEN)
            .children(library.clone(), ["Albums", "Artists"].map(SidebarItem::new));
        Sidebar::new(
            "Main",
            [
                SidebarSection::new([
                    place("Home", lucide::HOUSE),
                    place("Inbox", lucide::INBOX).badge("12"),
                    place("Search", lucide::SEARCH),
                    library,
                ])
                .title("Listen"),
                SidebarSection::new([
                    item("Morning run", lucide::LIST_ORDERED).menu([
                        MenuItem::new("Rename", || {}),
                        MenuItem::new("Share", || {}),
                    ]),
                    item("Rainy day", lucide::LIST_ORDERED).menu([
                        MenuItem::new("Rename", || {}),
                        MenuItem::new("Share", || {}),
                    ]),
                ])
                .title("Playlists")
                .action(
                    "Add a playlist",
                    |color| vector(lucide::PLUS, 16.0, color),
                    || {},
                ),
            ],
        )
        .footer(
            SidebarTile::new("Ada Lovelace", Avatar::new("Ada Lovelace").size(32.0))
                .subtitle("ada@example.com")
                .menu([
                    MenuEntry::Item(MenuItem::new("Account", || {})),
                    MenuEntry::Separator,
                    MenuEntry::Item(MenuItem::new("Log out", || {})),
                ]),
        )
    };
    framed(SidebarLayout::new(state, sidebar, page).narrow_below(400.0))
}

fn short(variant: SidebarVariant, collapse: SidebarCollapse, side: SidebarSide) -> Widget {
    let state = SidebarState::new(true);
    let page = page(&state, "Projects");
    let sidebar = move || {
        Sidebar::new(
            "Main",
            [SidebarSection::new([
                item("Projects", lucide::LAYERS).active(true),
                item("Reports", lucide::CHART_PIE),
                item("Team", lucide::USERS),
                item("Settings", lucide::SETTINGS),
            ])
            .title("Work")],
        )
        .variant(variant)
        .collapse(collapse)
        .side(side)
        .width(200.0)
    };
    framed(SidebarLayout::new(state, sidebar, page).narrow_below(400.0))
}

/// Folds to icons
///
/// The names show as hints then.
pub fn icons() -> Widget {
    short(
        SidebarVariant::Flush,
        SidebarCollapse::Icons,
        SidebarSide::Start,
    )
}

/// Floating
pub fn floating() -> Widget {
    short(
        SidebarVariant::Floating,
        SidebarCollapse::Hide,
        SidebarSide::Start,
    )
}

/// Inset
///
/// The page is a card on the background of the sidebar.
pub fn inset() -> Widget {
    short(
        SidebarVariant::Inset,
        SidebarCollapse::Icons,
        SidebarSide::Start,
    )
}

/// At the end
pub fn end() -> Widget {
    short(
        SidebarVariant::Flush,
        SidebarCollapse::Hide,
        SidebarSide::End,
    )
}

/// Loading
pub fn loading() -> Widget {
    let state = SidebarState::new(true);
    let page = page(&state, "Projects");
    let sidebar = || {
        let sections = [SidebarSection::loading(5).title("Projects")];
        Sidebar::new("Main", sections).width(200.0)
    };
    framed(SidebarLayout::new(state, sidebar, page).narrow_below(400.0))
}

/// Narrow window
///
/// The sidebar covers the page there. Press the button to see it.
pub fn narrow() -> Widget {
    let state = SidebarState::new(true);
    let page = page(&state, "Projects");
    let sidebar = || {
        let items = [
            item("Projects", lucide::LAYERS).active(true),
            item("Team", lucide::USERS),
        ];
        Sidebar::new("Main", [SidebarSection::new(items).title("Work")])
    };
    let layout = SidebarLayout::new(state, sidebar, page);
    framed(SizedBox::new().width(360.0).child(layout))
}
