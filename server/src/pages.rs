//! The pages people browse the registry with.
//!
//! Links are relative, so the site works under any path on a static host.

use crate::{
    catalog::{Catalog, split_name},
    icons::{Icons, Library, Link},
    schema::{Item, Kind, Summary},
};
use maud::{DOCTYPE, Markup, html};

const REPOSITORY: &str = "https://github.com/FabortLabs/incular-registry";

/// `root` is the relative path to the top of the site.
fn page(title: &str, root: &str, content: &Markup) -> String {
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="color-scheme" content="light dark";
                title { (title) }
                link rel="stylesheet" href={ (root) "style.css" };
            }
            body {
                header {
                    a href={ (root) "index.html" } { "Incular registry" }
                    a href=(REPOSITORY) { "Source" }
                }
                main { (content) }
            }
        }
    }
    .into_string()
}

pub fn index(catalog: &Catalog, icons: Option<&Icons>) -> String {
    let of_kind = |kind| {
        catalog
            .entries
            .iter()
            .map(|entry| &entry.item.summary)
            .filter(move |summary| summary.kind == kind)
    };
    let components = |group: Option<&str>| {
        of_kind(Kind::Component)
            .filter(|summary| split_name(&summary.name).0 == group)
            .collect()
    };
    let content = html! {
        h1 { "Components you own" }
        p.lead {
            "Add a component and its source is copied into your Incular app. "
            "Change it however you like."
        }
        pre { code { "cargo incular add button dialog" } }
        @if let Some(icons) = icons {
            p {
                a href="icons/index.html" {
                    (thousands(icons.count())) " icons from "
                    (icons.libraries.len()) " libraries"
                }
                " can be added the same way."
            }
        }
        (grid(components(None)))
        @for group in &catalog.groups {
            h2 id=(group.name) { (group.title) }
            p { (group.description) }
            (grid(components(Some(&group.name))))
        }
        h2 { "Foundations" }
        p { "Components bring these in when they need them." }
        ul {
            @for summary in of_kind(Kind::Foundation) {
                li {
                    a href={ "items/" (summary.name) ".html" } { (summary.name) }
                    ": " (summary.description)
                }
            }
        }
    };
    page("Incular registry", "", &content)
}

fn grid(summaries: Vec<&Summary>) -> Markup {
    html! {
        section.grid {
            @for summary in summaries {
                a.tile href={ "items/" (summary.name) ".html" } {
                    (preview(summary, ""))
                    strong { (summary.title) }
                    span { (summary.description) }
                }
            }
        }
    }
}

fn preview(summary: &Summary, root: &str) -> Markup {
    let image = |theme: &str| format!("{root}previews/{}-{theme}.png", summary.name);
    html! {
        picture {
            source srcset=(image("dark")) media="(prefers-color-scheme: dark)";
            img src=(image("light")) alt={ (summary.title) " preview" }
                width="480" loading="lazy";
        }
    }
}

pub fn item(item: &Item) -> String {
    let Summary {
        name,
        title,
        description,
        kind,
    } = &item.summary;
    let root = if split_name(name).0.is_some() {
        "../../"
    } else {
        "../"
    };
    let content = html! {
        h1 { (title) }
        p.lead { (description) }
        @if *kind == Kind::Component {
            (preview(&item.summary, root))
        }
        h2 { "Add it" }
        pre { code { "cargo incular add " (name) } }
        dl {
            dt { "Works with" }
            dd { "incular " (item.incular) }
            @if !item.requires.is_empty() {
                dt { "Also adds" }
                dd {
                    @for (index, required) in item.requires.iter().enumerate() {
                        @if index > 0 { ", " }
                        a href={ (root) "items/" (required) ".html" } { (required) }
                    }
                }
            }
            @if !item.dependencies.is_empty() {
                dt { "Crates" }
                dd {
                    @for (index, (name, version)) in item.dependencies.iter().enumerate() {
                        @if index > 0 { ", " }
                        (name) " " (version)
                    }
                }
            }
        }
        @if let Some(usage) = &item.usage {
            h2 { "Use it" }
            pre { code { (usage) } }
        }
        @for file in &item.files {
            h2 { (file.path) }
            pre { code { (file.content) } }
        }
    };
    page(&format!("{title} · Incular registry"), root, &content)
}

/// The icon libraries by maker.
pub fn icons(icons: &Icons) -> String {
    let content = html! {
        h1 { "Icons" }
        p.lead {
            (thousands(icons.count())) " icons from " (icons.libraries.len()) " libraries, by "
            "who makes them. Only the icons you add end up in your app, as code."
        }
        pre { code { "cargo incular add icons/lucide/house" } }
        div.makers {
            @for (maker, libraries) in icons.makers() {
                section {
                    h2 { (maker) }
                    ul {
                        @for library in libraries {
                            li {
                                a href={ (library.name) ".html" } { (library.title) }
                                span {
                                    (thousands(library.count)) " · " (library.category) " · "
                                    (library.license.name)
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    page("Icons · Incular registry", "../", &content)
}

/// One icon library. A script draws the icons.
pub fn library(library: &Library) -> String {
    let content = html! {
        p { a href="index.html" { "All icon libraries" } }
        h1 { (library.title) }
        p.lead { (thousands(library.count)) " icons" }
        dl {
            dt { "Made by" }
            dd { (link(&library.author)) }
            dt { "Licence" }
            dd {
                (link(&library.license))
                @if let Some(conditions) = &library.conditions { ". " (conditions) }
            }
        }
        noscript { p { "Seeing the icons takes JavaScript." } }
        div.search {
            input id="search" type="search" placeholder="Find an icon" aria-label="Find an icon";
            span id="status" role="status" {}
        }
        div.icons id="icons" data-library=(library.name) {}
        button id="more" type="button" hidden { "Show more" }
        div.chosen id="chosen" role="status" hidden {
            code {}
            button type="button" { "Copy" }
        }
        script src="../icons.js" defer {}
    };
    let title = format!("{} · Incular registry", library.title);
    page(&title, "../", &content)
}

fn link(link: &Link) -> Markup {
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

/// Absolute links, because the missing page can be at any depth.
pub fn not_found() -> String {
    let content = html! {
        h1 { "Not found" }
        p { "There is nothing here. " a href="/index.html" { "See every component" } "." }
    };
    page("Not found · Incular registry", "/", &content)
}
