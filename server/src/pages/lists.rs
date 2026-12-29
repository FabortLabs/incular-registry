//! The first page, the list of components and the page for missing ones.

use super::{Page, Parts, Section, address, contents, linked, picture, shell, side, thousands};
use crate::{
    catalog::{Catalog, Entry, split_name},
    extras::Extras,
    schema::Kind,
};
use maud::{Markup, html};

/// Examples that show the range of what there is, if the registry has them.
const FEATURED: [&str; 8] = [
    "data_table",
    "evilcharts/area_chart",
    "calendar",
    "kokonutui/boarding_pass",
    "color_picker",
    "smoothui/gantt_chart",
    "command",
    "cult/dynamic_island",
];

pub fn home(catalog: &Catalog, extras: &Extras, parts: Parts) -> String {
    let components: Vec<&Entry> = of_kind(catalog, Kind::Component).collect();
    let mut featured: Vec<&Entry> = FEATURED
        .iter()
        .filter_map(|name| {
            components
                .iter()
                .find(|entry| entry.item.summary.name == *name)
        })
        .copied()
        .collect();
    if featured.is_empty() {
        featured.extend(components.iter().take(FEATURED.len()));
    }
    let content = html! {
        main #main.home {
            h1 { "Components you own" }
            p.lead {
                "Add a component and its Rust source is copied into your Incular app. "
                "It is your code from then on: restyle it, trim it, change how it behaves."
            }
            div.hero-command { (shell("cargo incular add button dialog")) }
            p.actions {
                a.primary href="components/index.html" { "See the components" }
                a.button href="docs.html" { "Get started" }
            }
            ul.numbers {
                li { strong { (thousands(components.len())) } " components" }
                li { strong { (catalog.groups.len()) } " ported libraries" }
                @if let Some(icons) = &extras.icons {
                    li { strong { (thousands(icons.count())) } " icons" }
                }
            }
            section.grid {
                @for entry in featured { (tile(entry, "components/", "")) }
            }
            section.points {
                div {
                    h2 { "Try them here" }
                    p {
                        @if extras.live {
                            "Every example runs in the page: click it, type in it, tab through it."
                        } @else {
                            "Every component has an example with its code."
                        }
                    }
                }
                div {
                    h2 { "Accessible" }
                    p {
                        "They work with the keyboard and screen readers, in light and dark, and "
                        "are tested for it."
                    }
                }
                div {
                    h2 { "Nothing at run time" }
                    p {
                        "Only what you add is in your app, with no package to depend on. Updates "
                        "leave alone what you changed."
                    }
                }
            }
            @if !catalog.groups.is_empty() {
                h2 { "Ported libraries" }
                ul.cards {
                    @for group in &catalog.groups {
                        li {
                            a href={ "components/index.html#" (group.name) } { (group.title) }
                            span.count { (of_group(catalog, Some(&group.name)).len()) }
                            p { (group.description.split(", ported from").next().unwrap_or_default()) }
                        }
                    }
                }
            }
        }
    };
    Page {
        section: None,
        title: "",
        description: "Components and icons for Incular apps, added as source that is yours.",
        root: "",
        parts,
        script: None,
        content,
    }
    .render()
}

pub fn components(catalog: &Catalog, parts: Parts) -> String {
    let sections: Vec<(String, String, bool)> = std::iter::once(("base", "Base"))
        .chain(
            catalog
                .groups
                .iter()
                .map(|group| (group.name.as_str(), group.title.as_str())),
        )
        .chain([("foundations", "Foundations")])
        .map(|(id, title)| (id.to_owned(), title.to_owned(), false))
        .collect();
    let content = html! {
        div.columns.with-contents {
            (side(catalog, "../", None))
            main #main {
                h1 { "Components" }
                p.lead {
                    (thousands(of_kind(catalog, Kind::Component).count()))
                    " components to add, with their source. The base ones have one style; "
                    "the ported libraries each have their own."
                }
                div.search {
                    input #filter type="search" placeholder="Filter" aria-label="Filter components" hidden;
                    span #count role="status" {}
                }
                @if !catalog.groups.is_empty() {
                    nav.jumps aria-label="Libraries" {
                        (library("base", "Base", of_group(catalog, None).len()))
                        @for group in &catalog.groups {
                            (library(&group.name, &group.title, of_group(catalog, Some(&group.name)).len()))
                        }
                    }
                }
                section data-group {
                    h2 #base { "Base" }
                    p { "What most apps need, in one style." }
                    (grid(&of_group(catalog, None)))
                }
                @for group in &catalog.groups {
                    section data-group {
                        h2 id=(group.name) { (group.title) }
                        p { (linked(&group.description)) }
                        (grid(&of_group(catalog, Some(&group.name))))
                    }
                }
                section data-group {
                    h2 #foundations { "Foundations" }
                    p { "Components bring these in when they need them." }
                    ul.plain {
                        @for entry in of_kind(catalog, Kind::Foundation) {
                            @let summary = &entry.item.summary;
                            li data-item {
                                a href={ (summary.name) ".html" } { (summary.name) }
                                ": " (summary.description)
                            }
                        }
                    }
                }
            }
            (contents(&sections))
        }
    };
    Page {
        section: Some(Section::Components),
        title: "Components",
        description: "Every component in the registry, with a preview.",
        root: "../",
        parts,
        script: None,
        content,
    }
    .render()
}

fn of_group<'a>(catalog: &'a Catalog, group: Option<&str>) -> Vec<&'a Entry> {
    of_kind(catalog, Kind::Component)
        .filter(|entry| split_name(&entry.item.summary.name).0 == group)
        .collect()
}

fn of_kind(catalog: &Catalog, kind: Kind) -> impl Iterator<Item = &Entry> {
    catalog
        .entries
        .iter()
        .filter(move |entry| entry.item.summary.kind == kind)
}

/// Leads to a library's part of the list.
fn library(id: &str, title: &str, count: usize) -> Markup {
    html! {
        a href={ "#" (id) } { (title) " " span.count { (thousands(count)) } }
    }
}

fn grid(entries: &[&Entry]) -> Markup {
    html! {
        div.grid { @for entry in entries { (tile(entry, "", "../")) } }
    }
}

/// `base` leads to the components' pages, and `root` to the top.
fn tile(entry: &Entry, base: &str, root: &str) -> Markup {
    let summary = &entry.item.summary;
    html! {
        a.tile data-item href={ (base) (summary.name) ".html" } {
            span.frame {
                (picture(&summary.name, "", root, entry.size()))
            }
            strong { (summary.title) }
            span.about { (summary.description) }
        }
    }
}

/// `root` is absolute, because the missing page can be at any depth.
pub fn not_found(root: &str, parts: Parts) -> String {
    let content = html! {
        main #main {
            h1 { "Not found" }
            p {
                "There is nothing here. "
                a href={ (root) "components/index.html" } { "See every component" } "."
            }
        }
    };
    Page {
        section: None,
        title: "Not found",
        description: "There is nothing here.",
        root,
        parts,
        script: None,
        content,
    }
    .render()
}

/// The text of `llms.txt`: what there is, for programs that read. `base` is
/// the address of the site, or empty.
pub fn llms(catalog: &Catalog, base: &str) -> String {
    use std::fmt::Write as _;
    let mut text = String::from(
        "# Incular registry\n\n> Components and icons for Incular, a Rust GUI framework. `cargo \
         incular add <name>` copies a component's source into an app, with what it needs.\n\n\
         Each link is a page with the component's examples and source.\n",
    );
    for (title, kind) in [
        ("Components", Kind::Component),
        ("Foundations", Kind::Foundation),
    ] {
        // Writing to a string cannot fail.
        let _ = write!(text, "\n## {title}\n\n");
        for entry in of_kind(catalog, kind) {
            let summary = &entry.item.summary;
            let page = address(&summary.name).replace(".html", ".md");
            let _ = writeln!(
                text,
                "- [{}]({base}{page}): {}",
                summary.name, summary.description
            );
        }
    }
    text
}
