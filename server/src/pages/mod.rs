//! The pages people browse the registry with.
//!
//! Links are relative, so the site works under any path on a static host.

mod component;
mod docs;
mod icons;
mod lists;
mod themes;

pub use component::{component, markdown};
pub use docs::docs;
pub use icons::{icons, library};
pub use lists::{components, home, llms, not_found};
pub use themes::themes;

use crate::{
    catalog::{Catalog, split_name},
    extras::Link,
    highlight,
    schema::Kind,
};
use maud::{DOCTYPE, Markup, PreEscaped, html};

const REPOSITORY: &str = "https://github.com/FabortLabs/incular-registry";

/// What there is to link to.
#[derive(Clone, Copy, Debug)]
pub struct Parts {
    pub icons: bool,
    pub themes: bool,
}

/// The entries at the top of every page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Section {
    Components,
    Icons,
    Themes,
    Docs,
}

struct Page<'a> {
    /// Which entry at the top the page belongs to.
    section: Option<Section>,
    title: &'a str,
    description: &'a str,
    /// The relative path to the top of the site.
    root: &'a str,
    parts: Parts,
    /// The page's own script, besides those of every page.
    script: Option<&'a str>,
    content: Markup,
}

impl Page<'_> {
    fn render(&self) -> String {
        let root = self.root;
        let title = if self.title.is_empty() {
            "Incular registry".to_owned()
        } else {
            format!("{} · Incular registry", self.title)
        };
        html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    meta name="description" content=(self.description);
                    meta property="og:title" content=(title);
                    meta property="og:description" content=(self.description);
                    title { (title) }
                    link rel="icon" href={ (root) "icon.svg" } type="image/svg+xml";
                    link rel="preload" href={ (root) "fonts/inter.woff2" } as="font"
                        type="font/woff2" crossorigin;
                    link rel="stylesheet" href={ (root) "style.css" };
                    // Before anything is drawn, so that no other theme flashes.
                    script src={ (root) "theme.js" } {}
                    script type="module" src={ (root) "site.js" } data-root=(root) {}
                    @if let Some(script) = self.script {
                        script type="module" src={ (root) (script) } {}
                    }
                }
                body {
                    a.skip href="#main" { "Skip to the content" }
                    (self.header())
                    (self.content)
                    footer {
                        div.inner {
                            p { "The code you add is yours." }
                            nav aria-label="More" {
                                a href=(REPOSITORY) { "Source" }
                                a href={ (root) "llms.txt" } { "llms.txt" }
                                a href={ (root) "v1/index.json" } { "index.json" }
                            }
                        }
                    }
                }
            }
        }
        .into_string()
    }

    fn header(&self) -> Markup {
        let root = self.root;
        let entry = |section, address: &str, title: &str| {
            html! {
                a href={ (root) (address) }
                    aria-current=[(self.section == Some(section)).then_some("true")] { (title) }
            }
        };
        html! {
            header.top {
                div.inner {
                    button.menu.quiet type="button" data-menu hidden aria-expanded="false"
                        aria-label="Pages" { (PreEscaped(include_str!("../assets/menu.svg"))) }
                    a.brand href={ (root) "index.html" } {
                        img src={ (root) "icon.svg" } alt="" width="24" height="24";
                        "Incular registry"
                    }
                    nav aria-label="Site" {
                        (entry(Section::Docs, "docs.html", "Docs"))
                        (entry(Section::Components, "components/index.html", "Components"))
                        @if self.parts.icons {
                            (entry(Section::Icons, "icons/index.html", "Icons"))
                        }
                        @if self.parts.themes {
                            (entry(Section::Themes, "themes.html", "Themes"))
                        }
                    }
                    button.search-button type="button" data-search hidden {
                        span { "Search" } kbd { "/" }
                    }
                    a.icon href=(REPOSITORY) aria-label="Source on GitHub" {
                        (PreEscaped(include_str!("../assets/github.svg")))
                    }
                    button.icon.quiet type="button" data-mode hidden
                        aria-label="Switch between light and dark" {
                        (PreEscaped(include_str!("../assets/mode.svg")))
                    }
                }
            }
        }
    }
}

/// The list of pages beside those about components. `current` is the name of
/// the component that the page is about.
fn side(catalog: &Catalog, root: &str, current: Option<&str>) -> Markup {
    let entries = |group: Option<&str>, kind: Kind| {
        html! {
            ul {
                @for entry in &catalog.entries {
                    @let summary = &entry.item.summary;
                    @if split_name(&summary.name).0 == group && summary.kind == kind {
                        li {
                            a href={ (root) (address(&summary.name)) }
                                aria-current=[(Some(summary.name.as_str()) == current).then_some("page")] {
                                (summary.title)
                            }
                        }
                    }
                }
            }
        }
    };
    let group = current.and_then(|name| split_name(name).0);
    let foundation = catalog.entries.iter().any(|entry| {
        entry.item.summary.kind == Kind::Foundation
            && Some(entry.item.summary.name.as_str()) == current
    });
    // Closed where no component is shown, so that the libraries are in view.
    let base = current.is_some() && group.is_none() && !foundation;
    html! {
        nav.side aria-label="Components" {
            p { a href={ (root) "components/index.html" } { "Components" } }
            details open[base || catalog.groups.is_empty()] {
                summary { "Base" }
                (entries(None, Kind::Component))
            }
            @if !catalog.groups.is_empty() { p { "Ported libraries" } }
            @for candidate in &catalog.groups {
                details open[group == Some(candidate.name.as_str())] {
                    summary { (candidate.title) }
                    (entries(Some(&candidate.name), Kind::Component))
                }
            }
            details open[foundation] {
                summary { "Foundations" }
                (entries(None, Kind::Foundation))
            }
        }
    }
}

/// The list of a page's sections, by their ids.
fn contents(sections: &[(String, String, bool)]) -> Markup {
    html! {
        nav.contents aria-label="On this page" {
            p { "On this page" }
            ul {
                @for (id, title, inner) in sections {
                    li.inner[*inner] { a href={ "#" (id) } { (title) } }
                }
            }
        }
    }
}

/// How the site addresses an item from the top.
fn address(name: &str) -> String {
    format!("components/{name}.html")
}

/// The relative path from an item's page to the top.
fn root_of(name: &str) -> &'static str {
    if split_name(name).0.is_some() {
        "../../"
    } else {
        "../"
    }
}

/// Code with a button to copy it.
fn code(content: &Markup) -> Markup {
    html! {
        div.code {
            button.copy type="button" data-copy hidden { "Copy" }
            pre tabindex="0" { code { (content) } }
        }
    }
}

fn shell(command: &str) -> Markup {
    code(&html! { (command) })
}

fn rust(source: &str) -> Markup {
    code(&highlight::rust(source))
}

/// Tabs without a script are sections below each other.
fn tabs(label: &str, panels: &[(&str, Markup)]) -> Markup {
    html! {
        div.tabs data-tabs=(label) {
            @for (title, content) in panels {
                section data-tab=(title) { (content) }
            }
        }
    }
}

/// The image of an example, in the site's theme.
fn picture(name: &str, alt: &str, root: &str, [width, height]: [u32; 2]) -> Markup {
    html! {
        @for theme in crate::catalog::THEMES {
            img class={ "on-" (theme) } loading="lazy" width=(width) height=(height)
                src={ (root) "previews/" (name) "-" (theme) ".png" } alt=(alt);
        }
    }
}

/// `text` with its `<https://…>` as links.
fn linked(text: &str) -> Markup {
    let mut pieces = text.split('<');
    let first = pieces.next().unwrap_or_default();
    html! {
        (first)
        @for piece in pieces {
            @match piece.split_once('>') {
                Some((url, after)) if url.starts_with("https://") => {
                    a href=(url) { (url.trim_start_matches("https://")) } (after)
                }
                _ => { "<" (piece) }
            }
        }
    }
}

/// The name of someone or something, with a link if there is one.
fn linked_to(link: &Link) -> Markup {
    html! {
        @if let Some(url) = &link.url {
            a href=(url) { (link.name) }
        } @else {
            (link.name)
        }
    }
}

/// A number with commas, like 1,234.
fn thousands(number: usize) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}
