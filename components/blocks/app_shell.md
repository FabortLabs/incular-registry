# App shell

The frame of an app: a sidebar, a bar with the way to the page, and the page.

```sh
cargo incular add blocks/app_shell
```

- Works with incular 0.1.6
- Also adds: scroll_area, separator, sidebar, theme

## Usage

```rust
use crate::ui::{
    avatar::Avatar, blocks::app_shell::AppShell, breadcrumb::Breadcrumb, icons::lucide,
    menu::MenuItem, sidebar::{Sidebar, SidebarCollapse, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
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
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/bot icons/lucide/chart-pie icons/lucide/gallery-vertical-end icons/lucide/map icons/lucide/palette icons/lucide/settings icons/lucide/square-terminal`

## Examples

### Documentation

A version to choose, a search, and pages by section.

```rust
use crate::ui::{
    blocks::app_shell::AppShell, breadcrumb::Breadcrumb, icons::lucide, input::Input,
    menu::MenuItem, sidebar::{Sidebar, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
};
use incular::prelude::*;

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
```

Its icons: `cargo incular add icons/lucide/book-open`

### Folding sections

```rust
use crate::ui::{
    blocks::app_shell::AppShell, breadcrumb::Breadcrumb,
    sidebar::{Sidebar, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection},
    theme::Theme,
};
use incular::prelude::*;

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
```

### Floating

```rust
use crate::ui::{
    blocks::app_shell::AppShell, breadcrumb::Breadcrumb, icons::lucide, menu::MenuItem,
    sidebar::{Sidebar, SidebarState, SidebarVariant},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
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
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/bot icons/lucide/chart-pie icons/lucide/gallery-vertical-end icons/lucide/map icons/lucide/palette icons/lucide/square-terminal`

### Menus

The rows open menus in place of going somewhere.

```rust
use crate::ui::{
    blocks::app_shell::AppShell, breadcrumb::Breadcrumb, icons::lucide, menu::MenuItem,
    sidebar::{Sidebar, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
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
```

Its icons: `cargo incular add icons/lucide/gallery-vertical-end icons/lucide/rocket icons/lucide/users icons/lucide/wrench`

### Folded to icons

```rust
use crate::ui::{
    avatar::Avatar, blocks::app_shell::AppShell, breadcrumb::Breadcrumb, icons::lucide,
    menu::MenuItem, sidebar::{Sidebar, SidebarCollapse, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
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
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/bot icons/lucide/chart-pie icons/lucide/gallery-vertical-end icons/lucide/map icons/lucide/palette icons/lucide/square-terminal`

### Inset

With help and feedback at the bottom, and buttons for the page.

```rust
use crate::ui::{
    avatar::Avatar, blocks::app_shell::AppShell, breadcrumb::Breadcrumb,
    button::{Button, ButtonSize, ButtonVariant},
    icons::lucide, menu::MenuItem, sidebar::{Sidebar, SidebarState, SidebarVariant},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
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
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/bot icons/lucide/chart-pie icons/lucide/gallery-vertical-end icons/lucide/life-buoy icons/lucide/map icons/lucide/palette icons/lucide/send icons/lucide/square-terminal`

### Files

Folders open to show what is in them, however deep.

```rust
use crate::ui::{
    blocks::app_shell::AppShell, breadcrumb::Breadcrumb, icons::lucide,
    sidebar::{Sidebar, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection},
    theme::Theme, vector::{Vector, vector},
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
```

Its icons: `cargo incular add icons/lucide/file icons/lucide/folder`

### Calendar

Anything can be in a section.

```rust
use crate::ui::{
    avatar::Avatar, blocks::app_shell::AppShell, breadcrumb::Breadcrumb,
    calendar::Calendar, date::Date, icons::lucide, menu::MenuItem,
    sidebar::{Sidebar, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
};
use incular::prelude::*;

fn item(label: &str, icon: Vector) -> SidebarItem {
    SidebarItem::new(label).icon(move |color| vector(icon, 16.0, color))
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

const TODAY: Date = match Date::new(2026, 6, 12) {
    Some(date) => date,
    None => Date::MIN,
};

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
```

Its icons: `cargo incular add icons/lucide/calendar icons/lucide/circle-check`

### Sidebars on both sides

Each has a button of its own.

```rust
use crate::ui::{
    blocks::app_shell::AppShell, breadcrumb::Breadcrumb, icons::lucide, menu::MenuItem,
    sidebar::{Sidebar, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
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
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/bot icons/lucide/chart-pie icons/lucide/clock icons/lucide/gallery-vertical-end icons/lucide/lock icons/lucide/map icons/lucide/palette icons/lucide/square-terminal icons/lucide/users`

### Bar over everything

```rust
use crate::ui::{
    avatar::Avatar, blocks::app_shell::AppShell, breadcrumb::Breadcrumb, icons::lucide,
    input::Input, menu::MenuItem, sidebar::{Sidebar, SidebarState},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
};
use incular::prelude::*;

fn item(label: &str, icon: Vector) -> SidebarItem {
    SidebarItem::new(label).icon(move |color| vector(icon, 16.0, color))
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
```

Its icons: `cargo incular add icons/lucide/book-open icons/lucide/bot icons/lucide/chart-pie icons/lucide/map icons/lucide/palette icons/lucide/square-terminal`

### Dashboard

Figures, a chart and a table.

```rust
use crate::ui::{
    avatar::Avatar,
    blocks::{app_shell::AppShell, chart_card::ChartCard, stat_cards::StatCards},
    breadcrumb::Breadcrumb, button::{Button, ButtonSize},
    chart::{Chart, ChartCurve, ChartSeries},
    data_table::{DataColumn, DataTable},
    diceui::stat::{Stat, Trend},
    icons::lucide, menu::MenuItem,
    sidebar::{Sidebar, SidebarCollapse, SidebarState, SidebarVariant},
    sidebar_items::{SidebarItem, SidebarSection, SidebarTile},
    theme::Theme, vector::{Vector, vector},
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
```

Its icons: `cargo incular add icons/lucide/chart-line icons/lucide/circle-question-mark icons/lucide/gallery-vertical-end icons/lucide/layout-dashboard icons/lucide/settings icons/lucide/shopping-cart icons/lucide/users`

## ui/blocks/app_shell.rs

```rust
//! The frame of an app: a sidebar, a bar with the way to the page, and the
//! page.

use super::super::{
    scroll_area::ScrollArea,
    separator::Separator,
    sidebar::{Sidebar, SidebarLayout, SidebarSide, SidebarState, sidebar_trigger},
    theme::Theme,
};
use incular::prelude::*;
use std::rc::Rc;

type Build = Rc<dyn Fn() -> Sidebar>;

/// It fills its parent, and is 600 high in one that scrolls.
#[derive(Clone)]
pub struct AppShell {
    state: SidebarState,
    sidebar: Build,
    page: Widget,
    trail: Option<Widget>,
    actions: Option<Widget>,
    aside: Option<(SidebarState, Build)>,
    banner: Option<Widget>,
    fills: bool,
    narrow: f32,
}

impl AppShell {
    /// `sidebar` runs again when a signal that it reads changes. The page
    /// scrolls when it is higher than the window.
    #[must_use]
    pub fn new(
        state: SidebarState,
        sidebar: impl Fn() -> Sidebar + 'static,
        page: impl Into<Widget>,
    ) -> Self {
        Self {
            state,
            sidebar: Rc::new(sidebar),
            page: page.into(),
            trail: None,
            actions: None,
            aside: None,
            banner: None,
            fills: false,
            narrow: 640.0,
        }
    }

    /// Says where people are, such as a `Breadcrumb`.
    #[must_use]
    pub fn trail(mut self, trail: impl Into<Widget>) -> Self {
        self.trail = Some(trail.into());
        self
    }

    /// Controls at the end of the bar.
    #[must_use]
    pub fn actions(mut self, actions: impl Into<Widget>) -> Self {
        self.actions = Some(actions.into());
        self
    }

    /// Another sidebar, on the other side of the page.
    #[must_use]
    pub fn aside(mut self, state: SidebarState, aside: impl Fn() -> Sidebar + 'static) -> Self {
        self.aside = Some((state, Rc::new(aside)));
        self
    }

    /// Puts the bar over the sidebars too, with `brand` at its start.
    #[must_use]
    pub fn banner(mut self, brand: impl Into<Widget>) -> Self {
        self.banner = Some(brand.into());
        self
    }

    /// Gives the page the room there is, for one that scrolls by itself.
    #[must_use]
    pub fn fills(mut self) -> Self {
        self.fills = true;
        self
    }

    /// The width below which the sidebar covers the page. Defaults to 640.
    #[must_use]
    pub fn narrow_below(mut self, width: f32) -> Self {
        self.narrow = width;
        self
    }

    fn bar(&self, theme: &Theme) -> Widget {
        let line = || SizedBox::new().height(16.0).child(Separator::vertical());
        let mut parts: Vec<Widget> = vec![sidebar_trigger(&self.state).into(), line().into()];
        if let Some(brand) = &self.banner {
            parts.push(brand.clone());
            parts.push(line().into());
        }
        let trail = self.trail.clone();
        parts.push(Expanded::new(trail.unwrap_or_else(|| SizedBox::shrink().into())).into());
        parts.extend(self.actions.clone());
        parts.extend(
            self.aside
                .as_ref()
                .map(|(state, _)| sidebar_trigger(state).into()),
        );
        let bar = Container::new()
            .height(56.0)
            .padding(EdgeInsets::symmetric(12.0, 0.0))
            .child(Row::new(parts).spacing(8.0));
        let line = Container::new().height(1.0).color(theme.border);
        Column::new([bar, line])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        let page = Semantics::new(if self.fills {
            self.page.clone()
        } else {
            let page = Padding::new(EdgeInsets::all(16.0), self.page.clone());
            ScrollArea::new(page).into()
        })
        .role(SemanticRole::Main)
        .container(true)
        .explicit_child_nodes(true);
        let under = |bar: Widget, rest: Widget| -> Widget {
            Column::new([bar, Expanded::new(rest).into()])
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .into()
        };
        let layout = |state: &SidebarState, sidebar: &Build, side, page| {
            let sidebar = sidebar.clone();
            SidebarLayout::new(state.clone(), move || sidebar().side(side), page)
                .narrow_below(self.narrow)
        };
        let mut page: Widget = page.into();
        if self.banner.is_none() {
            page = under(self.bar(theme), page);
        }
        if let Some((state, aside)) = &self.aside {
            page = layout(state, aside, SidebarSide::End, page).into();
        }
        let page = layout(&self.state, &self.sidebar, SidebarSide::Start, page).into();
        if self.banner.is_none() {
            return page;
        }
        let page = under(self.bar(theme), page);
        LimitedBox::new(Container::new().color(theme.background).child(page))
            .max_height(600.0)
            .into()
    }
}

impl From<AppShell> for Widget {
    fn from(value: AppShell) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from shadcn/ui, <https://github.com/shadcn-ui/ui>, under the MIT License:
//
// Copyright (c) 2023 shadcn
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
