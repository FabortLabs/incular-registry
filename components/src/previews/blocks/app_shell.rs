use crate::ui::{
    avatar::Avatar,
    blocks::{app_shell::AppShell, chart_card::ChartCard, stat_cards::StatCards},
    breadcrumb::Breadcrumb,
    button::{Button, ButtonSize, ButtonVariant},
    calendar::Calendar,
    chart::{Chart, ChartCurve, ChartSeries},
    data_table::{DataColumn, DataTable},
    date::Date,
    diceui::stat::{Stat, Trend},
    icons::lucide,
    input::Input,
    menu::MenuItem,
    sidebar::{Sidebar, SidebarCollapse, SidebarState, SidebarVariant},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme,
    vector::{Vector, vector},
};
use incular::prelude::*;

fn item(label: &str, icon: Vector) -> SidebarItem {
    SidebarItem::new(label).icon(move |color| vector(icon, 16.0, color))
}

/// A square with an icon, for a workspace.
fn badge(icon: Vector) -> Widget {
    Builder::new(move |context| {
        let theme = Theme::of(context);
        Container::new()
            .width(32.0)
            .height(32.0)
            .alignment(Alignment::CENTER)
            .decoration(
                BoxDecoration::new()
                    .color(theme.primary)
                    .border_radius(BorderRadius::circular(theme.radius)),
            )
            .child(vector(icon, 16.0, theme.primary_foreground))
            .into()
    })
    .into()
}

fn workspace() -> SidebarTile {
    SidebarTile::new("Harbour", badge(lucide::GALLERY_VERTICAL_END))
        .subtitle("Team plan")
        .menu(["Harbour", "Lighthouse", "Dry dock"].map(|name| MenuItem::new(name, || {})))
}

fn account() -> SidebarTile {
    SidebarTile::new("Ada Lovelace", Avatar::new("Ada Lovelace").size(32.0))
        .subtitle("ada@example.com")
        .menu(["Account", "Billing", "Log out"].map(|name| MenuItem::new(name, || {})))
}

fn trail(current: &str) -> Breadcrumb {
    Breadcrumb::new("Path", current).link("Harbour", || {})
}

/// Where the content of your page goes.
fn page() -> Widget {
    Builder::new(|context| {
        let theme = Theme::of(context);
        let block = |height: f32| {
            Container::new().height(height).decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius + 4.0)),
            )
        };
        let top = Row::new([block(120.0), block(120.0), block(120.0)].map(Expanded::new));
        Column::new([top.spacing(16.0).into(), Widget::from(block(420.0))])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .spacing(16.0)
            .into()
    })
    .into()
}

fn tools() -> SidebarSection {
    SidebarSection::new([
        item("Playground", lucide::SQUARE_TERMINAL).active(true),
        item("Models", lucide::BOT),
        item("Documentation", lucide::BOOK_OPEN),
    ])
    .title("Tools")
}

fn projects() -> SidebarSection {
    let actions = || ["Open", "Share", "Remove"].map(|name| MenuItem::new(name, || {}));
    SidebarSection::new([
        item("Design", lucide::PALETTE).menu(actions()),
        item("Sales", lucide::CHART_PIE).menu(actions()),
        item("Travel", lucide::MAP).menu(actions()),
    ])
    .title("Projects")
}

pub fn preview() -> Widget {
    let open = Signal::new(true);
    let sidebar = move || {
        let settings = item("Settings", lucide::SETTINGS).children(
            open.clone(),
            ["General", "Team", "Billing"].map(SidebarItem::new),
        );
        let tools = SidebarSection::new([
            item("Playground", lucide::SQUARE_TERMINAL).active(true),
            item("Models", lucide::BOT),
            item("Documentation", lucide::BOOK_OPEN),
            settings,
        ]);
        Sidebar::new("Main", [tools.title("Tools"), projects()])
            .header(workspace())
            .footer(account())
            .collapse(SidebarCollapse::Icons)
    };
    AppShell::new(SidebarState::new(true), sidebar, page())
        .trail(trail("Playground"))
        .into()
}

/// Documentation
///
/// A version to choose, a search, and pages by section.
pub fn docs() -> Widget {
    let (query, version) = (TextEditingController::new(), Signal::new("1.4"));
    let sidebar = move || {
        let chosen = version.clone();
        let versions = ["1.4", "1.3", "1.2"].map(|name| {
            let chosen = chosen.clone();
            MenuItem::new(name, move || {
                chosen.set(name);
            })
        });
        let header = Column::new([
            SidebarTile::new("Documentation", badge(lucide::BOOK_OPEN))
                .subtitle(version.get())
                .menu(versions)
                .into(),
            Widget::from(Input::new("Search", query.clone()).placeholder("Search the pages")),
        ])
        .main_axis_size(MainAxisSize::Min)
        .spacing(8.0);
        let section = |title: &str, pages: &[&str]| {
            let pages = pages
                .iter()
                .map(|page| SidebarItem::new(*page).active(*page == "Data"));
            SidebarSection::new(pages).title(title)
        };
        Sidebar::new(
            "Pages",
            [
                section("Start", &["Installation", "Project structure"]),
                section("Build", &["Routing", "Data", "Styling", "Testing"]),
                section("Reference", &["Components", "Files", "Functions"]),
            ],
        )
        .header(header)
    };
    AppShell::new(SidebarState::new(true), sidebar, page())
        .trail(Breadcrumb::new("Path", "Data").link("Build", || {}))
        .into()
}

/// Folding sections
pub fn folding() -> Widget {
    let open = [true, true, false].map(Signal::new);
    let sidebar = move || {
        let [start, build, reference] = open.clone();
        let pages =
            |pages: &[&str]| SidebarSection::new(pages.iter().map(|page| SidebarItem::new(*page)));
        Sidebar::new(
            "Pages",
            [
                pages(&["Installation", "Project structure"])
                    .title("Start")
                    .folding(start),
                pages(&["Routing", "Data", "Styling"])
                    .title("Build")
                    .folding(build),
                pages(&["Components", "Files"])
                    .title("Reference")
                    .folding(reference),
            ],
        )
    };
    AppShell::new(SidebarState::new(true), sidebar, page())
        .trail(trail("Installation"))
        .into()
}

/// Floating
pub fn floating() -> Widget {
    let sidebar = || {
        Sidebar::new("Main", [tools(), projects()])
            .header(workspace())
            .variant(SidebarVariant::Floating)
    };
    AppShell::new(SidebarState::new(true), sidebar, page())
        .trail(trail("Playground"))
        .into()
}

/// Menus
///
/// The rows open menus in place of going somewhere.
pub fn menus() -> Widget {
    let sidebar = || {
        let menu = |label: &str, icon, entries: &[&str]| {
            let entries = entries.iter().map(|entry| MenuItem::new(*entry, || {}));
            item(label, icon).opens(entries)
        };
        let rows = [
            menu("Start", lucide::ROCKET, &["Installation", "Structure"]),
            menu("Build", lucide::WRENCH, &["Routing", "Data", "Styling"]),
            menu("Community", lucide::USERS, &["Forum", "Events"]),
        ];
        Sidebar::new("Main", [SidebarSection::new(rows)]).header(workspace())
    };
    AppShell::new(SidebarState::new(true), sidebar, page())
        .trail(trail("Start"))
        .into()
}

/// Folded to icons
pub fn icons() -> Widget {
    let sidebar = || {
        Sidebar::new("Main", [tools(), projects()])
            .header(workspace())
            .footer(account())
            .collapse(SidebarCollapse::Icons)
    };
    AppShell::new(SidebarState::new(false), sidebar, page())
        .trail(trail("Playground"))
        .into()
}

/// Inset
///
/// With help and feedback at the bottom, and buttons for the page.
pub fn inset() -> Widget {
    let sidebar = || {
        let help = [
            item("Support", lucide::LIFE_BUOY).small(),
            item("Feedback", lucide::SEND).small(),
        ];
        Sidebar::new("Main", [tools(), projects()])
            .header(workspace())
            .bottom(SidebarSection::new(help))
            .footer(account())
            .variant(SidebarVariant::Inset)
    };
    let share = Button::new("Share")
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Small)
        .on_press(|| {});
    AppShell::new(SidebarState::new(true), sidebar, page())
        .trail(trail("Playground"))
        .actions(share)
        .into()
}

/// Files
///
/// Folders open to show what is in them, however deep.
pub fn files() -> Widget {
    let [src, ui, tests] = [true, true, false].map(Signal::new);
    let sidebar = move || {
        let file = |name: &str| item(name, lucide::FILE);
        let folder = |name: &str, open: &Signal<bool>, content: Vec<SidebarItem>| {
            item(name, lucide::FOLDER).children(open.clone(), content)
        };
        let ui = folder("ui", &ui, vec![file("button.rs"), file("card.rs")]);
        let files = [
            folder(
                "src",
                &src,
                vec![ui, file("app.rs").active(true), file("main.rs")],
            ),
            folder("tests", &tests, vec![file("app.rs")]),
            file("Cargo.toml"),
            file("README.md"),
        ];
        let changes = [file("app.rs").badge("M"), file("card.rs").badge("U")];
        Sidebar::new(
            "Files",
            [
                SidebarSection::new(changes).title("Changes"),
                SidebarSection::new(files).title("Files"),
            ],
        )
    };
    AppShell::new(SidebarState::new(true), sidebar, page())
        .trail(Breadcrumb::new("Path", "app.rs").link("src", || {}))
        .into()
}

const TODAY: Date = match Date::new(2026, 6, 12) {
    Some(date) => date,
    None => Date::MIN,
};

/// Calendar
///
/// Anything can be in a section.
pub fn calendar() -> Widget {
    let [ada, team, holidays] = [true, true, false].map(Signal::new);
    let selected = Signal::new(Some(TODAY));
    let sidebar = move || {
        let selected = selected.clone();
        let month = move |_| Calendar::new(selected.clone(), TODAY).into();
        let calendar = |name: &str, on: &Signal<bool>| {
            let shown = on.get();
            let icon = if shown {
                lucide::CIRCLE_CHECK
            } else {
                lucide::CALENDAR
            };
            let on = on.clone();
            item(name, icon).on_press(move || {
                on.set(!shown);
            })
        };
        let calendars = [
            calendar("Ada", &ada),
            calendar("The team", &team),
            calendar("Holidays", &holidays),
        ];
        Sidebar::new(
            "Calendars",
            [
                SidebarSection::other(month),
                SidebarSection::new(calendars).title("Calendars"),
            ],
        )
        .width(280.0)
        .footer(account())
    };
    AppShell::new(SidebarState::new(true), sidebar, page())
        .trail(Breadcrumb::new("Path", "June 2026"))
        .into()
}

/// Sidebars on both sides
///
/// Each has a button of its own.
pub fn both_sides() -> Widget {
    let main = || {
        Sidebar::new("Main", [tools(), projects()])
            .header(workspace())
            .width(220.0)
    };
    let aside = || {
        let facts = [
            item("Ada and two others", lucide::USERS),
            item("Changed today", lucide::CLOCK),
            item("Only for the team", lucide::LOCK),
        ];
        Sidebar::new(
            "About this page",
            [SidebarSection::new(facts).title("Page")],
        )
        .width(220.0)
    };
    AppShell::new(SidebarState::new(true), main, page())
        .aside(SidebarState::new(true), aside)
        .trail(trail("Playground"))
        .narrow_below(480.0)
        .into()
}

/// Bar over everything
pub fn banner() -> Widget {
    let query = TextEditingController::new();
    let search = Input::new("Search", query).placeholder("Search");
    let brand = Builder::new(|context| {
        let theme = Theme::of(context);
        Text::new("Harbour")
            .style(Theme::label(theme.foreground))
            .into()
    });
    let sidebar = || Sidebar::new("Main", [tools(), projects()]).footer(account());
    AppShell::new(SidebarState::new(true), sidebar, page())
        .banner(brand)
        .trail(Breadcrumb::new("Path", "Playground").link("Tools", || {}))
        .actions(SizedBox::new().width(200.0).child(search))
        .into()
}

struct Document {
    name: &'static str,
    state: &'static str,
    pages: u16,
}

const DOCUMENTS: [Document; 6] = [
    Document {
        name: "Cover letter",
        state: "Done",
        pages: 1,
    },
    Document {
        name: "Contents",
        state: "Done",
        pages: 2,
    },
    Document {
        name: "Summary",
        state: "In review",
        pages: 4,
    },
    Document {
        name: "Technical approach",
        state: "In review",
        pages: 27,
    },
    Document {
        name: "Budget",
        state: "Started",
        pages: 9,
    },
    Document {
        name: "Risks",
        state: "Started",
        pages: 6,
    },
];

const WEEKS: [&str; 12] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12",
];
const VISITORS: [f32; 12] = [
    222.0, 297.0, 267.0, 342.0, 373.0, 301.0, 345.0, 409.0, 359.0, 461.0, 427.0, 492.0,
];

/// Dashboard
///
/// Figures, a chart and a table.
pub fn dashboard() -> Widget {
    let sidebar = || {
        let pages = [
            item("Dashboard", lucide::LAYOUT_DASHBOARD).active(true),
            item("Orders", lucide::SHOPPING_CART).badge("12"),
            item("Reports", lucide::CHART_LINE),
            item("Team", lucide::USERS),
        ];
        let help = [
            item("Settings", lucide::SETTINGS),
            item("Help", lucide::CIRCLE_QUESTION_MARK),
        ];
        Sidebar::new("Main", [SidebarSection::new(pages)])
            .header(workspace())
            .bottom(SidebarSection::new(help))
            .footer(account())
            .variant(SidebarVariant::Inset)
            .collapse(SidebarCollapse::Icons)
            .width(220.0)
    };
    let stats = StatCards::new([
        Stat::new("Revenue", "$12,480").trend(Trend::Good, "↑ 12.5%"),
        Stat::new("New customers", "1,234").trend(Trend::Bad, "↓ 20%"),
        Stat::new("Accounts", "45,678").trend(Trend::Good, "↑ 8.1%"),
        Stat::new("Growth", "4.5%").trend(Trend::Neutral, "The same"),
    ])
    .narrowest(140.0);
    let ranges = [(12, "12 weeks"), (6, "6 weeks"), (3, "3 weeks")];
    let chart = ChartCard::new("Visitors", ranges, |weeks| {
        let from = WEEKS.len() - weeks;
        let visitors = ChartSeries::area("Visitors", VISITORS.into_iter().skip(from));
        Chart::new(
            "Visitors per week",
            WEEKS.into_iter().skip(from),
            [visitors],
        )
        .curve(ChartCurve::Smooth)
        .into()
    })
    .height(200.0);
    let columns = [
        DataColumn::new("Document", |document: &Document| document.name.into())
            .sort_by(|a, b| a.name.cmp(b.name))
            .flex(2),
        DataColumn::new("State", |document: &Document| document.state.into()),
        DataColumn::new("Pages", |document: &Document| document.pages.to_string())
            .sort_by(|a, b| a.pages.cmp(&b.pages))
            .align_end(),
    ];
    let table = DataTable::new("Documents", columns, DOCUMENTS).page_size(4);
    let page = Column::new([stats.into(), chart.into(), Widget::from(table)])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(16.0);
    AppShell::new(SidebarState::new(true), sidebar, page)
        .trail(Breadcrumb::new("Path", "Dashboard"))
        .actions(
            Button::new("New document")
                .size(ButtonSize::Small)
                .on_press(|| {}),
        )
        .into()
}
