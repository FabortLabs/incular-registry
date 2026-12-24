//! The pages people browse the registry with.
//!
//! Links are relative, so the site works under any path on a static host.

use crate::{
    catalog::{Catalog, split_name},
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

pub fn index(catalog: &Catalog) -> String {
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

/// Absolute links, because the missing page can be at any depth.
pub fn not_found() -> String {
    let content = html! {
        h1 { "Not found" }
        p { "There is nothing here. " a href="/index.html" { "See every component" } "." }
    };
    page("Not found · Incular registry", "/", &content)
}
