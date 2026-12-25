//! How to use the registry.

use super::{Page, Parts, Section, code, contents, rust, shell, side};
use crate::catalog::Catalog;
use maud::{Markup, html};

const APP: &str = r#"mod ui;

use incular::prelude::*;
use ui::{button::Button, theme::Theme};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let count = Signal::new(0_u32);
    let app = Application::new(move |_| {
        let presses = count.clone();
        let button = Button::new(format!("Pressed {} times", count.get()))
            .on_press(move || presses.update(|count| *count += 1));
        Directionality::new(
            TextDirection::Ltr,
            // Around the whole app: components read their colors from it.
            Theme::light().scope(Center::new(button)),
        )
        .into()
    })?;
    incular::run(app)?;
    Ok(())
}
"#;

const SCOPES: &str = "Application::new(move |context| {
    let page = TimeZone::new(offset).scope(Theme::light().scope(page()));
    Directionality::new(TextDirection::Ltr, Clipboard::scope(context, page)).into()
})
";

const ICON: &str = "use ui::{icons::lucide, vector::vector};

let house = vector(lucide::HOUSE, 24.0, theme.foreground);
";

const SECTIONS: [(&str, &str); 6] = [
    ("start", "Start"),
    ("theme", "Theme"),
    ("update", "Update"),
    ("icons", "Icons"),
    ("own", "Your own registry"),
    ("agents", "For assistants"),
];

pub fn docs(catalog: &Catalog, base: &str, parts: Parts) -> String {
    let shown = |id: &str| id != "icons" || parts.icons;
    let sections: Vec<(String, String, bool)> = SECTIONS
        .into_iter()
        .filter(|(id, _)| shown(id))
        .map(|(id, title)| (id.to_owned(), title.to_owned(), false))
        .collect();
    let content = html! {
        div.columns.with-contents {
            (side(catalog, "", None))
            main #main {
                h1 { "Docs" }
                p.lead { "Add components to an Incular app, theme them, and keep them up to date." }
                @for (id, title, _) in &sections {
                    h2 id=(id) { (title) }
                    (section(id, base, parts))
                }
            }
            (contents(&sections))
        }
    };
    Page {
        section: Some(Section::Docs),
        title: "Docs",
        description: "Add components to an Incular app, theme them, and keep them up to date.",
        root: "",
        parts,
        script: None,
        content,
    }
    .render()
}

fn section(id: &str, base: &str, parts: Parts) -> Markup {
    match id {
        "start" => start(),
        "theme" => html! {
            p {
                code { "ui/theme.rs" } " holds every colour, corner and text style. Change it "
                "there and every component follows. " code { "Theme::light()" } " and "
                code { "Theme::dark()" } " are the two that come with it"
                @if parts.themes {
                    "; " a href="themes.html" { "edit them in the browser" } " and copy the file"
                }
                "."
            }
            p {
                "Two more things go around the whole app when its components need them. "
                a href="components/clipboard.html" { code { "Clipboard::scope" } }
                " lets them copy, and " a href="components/now.html" { code { "TimeZone::scope" } }
                " tells clocks and calendars how far they are from UTC:"
            }
            (rust(SCOPES))
        },
        "update" => update(),
        "icons" => html! {
            p { "Each icon is added on its own, so an app has only those it uses:" }
            (shell("cargo incular icons house\ncargo incular add icons/lucide/house icons/heroicons/bell"))
            p { "The icons of a library are constants in one file. " code { "vector" } " draws them:" }
            (rust(ICON))
            p {
                "Icons with colours of their own keep them. The libraries have different licences: "
                "the command says what each asks for."
            }
        },
        "own" => own(base),
        _ => html! {
            p {
                a href="llms.txt" { "llms.txt" } " lists every component with a link to its page as "
                "Markdown, which has the example and the whole source. Each component's page can "
                "also be copied like that."
            }
        },
    }
}

fn start() -> Markup {
    html! {
        ol {
            li {
                "Install the command line tool:"
                // `add` is on this branch until it is merged.
                (shell(
                    "cargo install --git https://github.com/FabortLabs/incular --branch \
                     feat/registry incular-cli",
                ))
            }
            li { "Make an app, or go to one you have:" (shell("cargo incular new my_app\ncd my_app")) }
            li {
                "Add components. What they need comes along:"
                (shell("cargo incular add button dialog"))
            }
            li { "Use them. This is a whole app:" (rust(APP)) }
            li { "Run it:" (shell("cargo incular run")) }
        }
        p {
            "The files are in " code { "src/ui" } ". Ported components are in a directory for their "
            "library: " code { "magicui/marquee" } " is " code { "src/ui/magicui/marquee.rs" } "."
        }
    }
}

fn update() -> Markup {
    html! {
        p {
            code { "registry.lock" } ", beside the components, records what was added. Keep it in "
            "version control."
        }
        (shell("cargo incular diff\ncargo incular update"))
        p {
            code { "update" } " replaces the files that are still as they were added. It leaves the "
            "ones you changed and tells you when the registry changed them too. "
            code { "--overwrite" } " takes the registry's."
        }
    }
}

fn own(base: &str) -> Markup {
    let url = if base.is_empty() {
        "https://registry.example.com"
    } else {
        base.trim_end_matches('/')
    };
    html! {
        p {
            "A registry is a set of static files, so any web host or a directory can be one. Say "
            "which in the app's " code { "Incular.toml" } ":"
        }
        (code(&html! { "[registry]\nurl = \"" (url) "\"\ndir = \"src/ui\"\n" }))
        p { "Its files are code that your app runs: use only registries you trust." }
    }
}
