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
    schema::Summary,
};
use maud::{DOCTYPE, Markup, PreEscaped, html};

const REPOSITORY: &str = "https://github.com/FabortLabs/incular-registry";

/// What there is to link to.
#[derive(Clone, Copy, Debug)]
pub struct Parts {
    pub icons: bool,
    pub themes: bool,
}

struct Page<'a> {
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
                        p {
                            "The code you add is yours. "
                            a href=(REPOSITORY) { "Source" } " · "
                            a href={ (root) "llms.txt" } { "llms.txt" } " · "
                            a href={ (root) "v1/index.json" } { "index.json" }
                        }
                    }
                }
            }
        }
        .into_string()
    }

    fn header(&self) -> Markup {
        let root = self.root;
        html! {
            header.top {
                a.brand href={ (root) "index.html" } { "Incular registry" }
                nav aria-label="Site" {
                    a href={ (root) "components/index.html" } { "Components" }
                    @if self.parts.icons {
                        a href={ (root) "icons/index.html" } { "Icons" }
                    }
                    @if self.parts.themes {
                        a href={ (root) "themes.html" } { "Themes" }
                    }
                    a href={ (root) "docs.html" } { "Docs" }
                }
                button.search-button type="button" data-search hidden {
                    span { "Search" } kbd { "/" }
                }
                button.mode type="button" data-mode hidden aria-label="Switch between light and dark" {
                    (PreEscaped(include_str!("../assets/mode.svg")))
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
fn picture(summary: &Summary, root: &str, height: u32) -> Markup {
    html! {
        @for theme in crate::catalog::THEMES {
            img class={ "on-" (theme) } loading="lazy" width="480" height=(height)
                src={ (root) "previews/" (summary.name) "-" (theme) ".png" }
                alt={ (summary.title) " example" };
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

/// The title of the group an item is in.
fn group_title<'a>(catalog: &'a Catalog, name: &str) -> Option<&'a str> {
    let group = split_name(name).0?;
    catalog
        .groups
        .iter()
        .find(|candidate| candidate.name == group)
        .map(|group| group.title.as_str())
}
