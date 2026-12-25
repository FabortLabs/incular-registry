//! The page of one component, also as Markdown.

use super::{
    Page, Parts, REPOSITORY, address, code, group_title, linked, picture, root_of, rust, shell,
    tabs,
};
use crate::{
    catalog::{Catalog, Entry, split_name},
    schema::{Item, Kind, Summary},
};
use maud::{Markup, html};
use std::fmt::Write as _;

pub fn component(catalog: &Catalog, entry: &Entry, live: bool, parts: Parts) -> String {
    let item = &entry.item;
    let Summary {
        name,
        title,
        description,
        kind,
    } = &item.summary;
    let root = root_of(name);
    let group = split_name(name).0;
    let siblings: Vec<&Summary> = catalog
        .entries
        .iter()
        .map(|entry| &entry.item.summary)
        .filter(|summary| split_name(&summary.name).0 == group && summary.kind == *kind)
        .collect();
    let users: Vec<&Summary> = catalog
        .entries
        .iter()
        .filter(|entry| entry.item.requires.contains(name))
        .map(|entry| &entry.item.summary)
        .collect();
    let content = html! {
        div.with-side.with-contents {
            nav.side aria-label="Components" {
                p {
                    a href={ (root) "components/index.html" } { "All components" }
                }
                p.group { (group_title(catalog, name).unwrap_or("Base")) }
                ul {
                    @for summary in &siblings {
                        li {
                            a href={ (root) (address(&summary.name)) }
                                aria-current=[(summary.name == *name).then_some("page")] {
                                (summary.title)
                            }
                        }
                    }
                }
            }
            main #main {
                div.heading {
                    h1 { (title) }
                    div.tools {
                        button type="button" data-copy-page={ (root) (markdown_address(name)) } hidden {
                            "Copy page"
                        }
                        a href={ (root) (markdown_address(name)) } { "Markdown" }
                        a href={ (REPOSITORY) "/blob/master/components/src/ui/" (name) ".rs" } { "GitHub" }
                    }
                }
                p.lead { (description) }
                @if *kind == Kind::Component { (example(entry, root, live)) }
                h2 #install { "Add it" }
                (tabs("Ways to add it", &[
                    ("Command", shell(&format!("cargo incular add {name}"))),
                    ("By hand", by_hand(item, root)),
                ]))
                (facts(item, root, &users))
                h2 #source { "Source" }
                @for file in &item.files {
                    details open[item.files.len() == 1] {
                        summary { code { "ui/" (file.path) } }
                        div.long data-long { (rust(&file.content)) }
                    }
                }
                @if let Some(group) = group.and_then(|group| {
                    catalog.groups.iter().find(|candidate| candidate.name == group)
                }) {
                    h2 #origin { (group.title) }
                    p { (linked(&group.description)) }
                    p { "The licence's notice is at the end of the source, where it has to stay." }
                }
                (neighbours(&siblings, name, root))
            }
            (contents(item))
        }
    };
    Page {
        title,
        description,
        root,
        parts,
        script: None,
        content,
    }
    .render()
}

/// Links to the items before and after the one called `name`.
fn neighbours(siblings: &[&Summary], name: &str, root: &str) -> Markup {
    let at = siblings.iter().position(|summary| summary.name == name);
    let previous = at.and_then(|at| siblings.get(at.checked_sub(1)?));
    let next = at.and_then(|at| siblings.get(at + 1));
    html! {
        nav.steps aria-label="Neighbours" {
            @if let Some(summary) = previous {
                a rel="prev" href={ (root) (address(&summary.name)) } { "← " (summary.title) }
            }
            span {}
            @if let Some(summary) = next {
                a rel="next" href={ (root) (address(&summary.name)) } { (summary.title) " →" }
            }
        }
    }
}

fn contents(item: &Item) -> Markup {
    let summary = &item.summary;
    html! {
        nav.contents aria-label="On this page" {
            p { "On this page" }
            ul {
                @if summary.kind == Kind::Component { li { a href="#example" { "Example" } } }
                li { a href="#install" { "Add it" } }
                li { a href="#needs" { "What it needs" } }
                li { a href="#source" { "Source" } }
                @if split_name(&summary.name).0.is_some() { li { a href="#origin" { "Where it is from" } } }
            }
        }
    }
}

fn example(entry: &Entry, root: &str, live: bool) -> Markup {
    let summary = &entry.item.summary;
    let height = entry.height();
    let address = format!("{root}live.html?show={}", summary.name);
    let preview = html! {
        div.preview data-live=[live.then_some(&address)] data-title=(summary.title) {
            div.bar hidden {
                div.sizes role="group" aria-label="Width" {
                    button type="button" data-width="375" { "Phone" }
                    button type="button" data-width="768" { "Tablet" }
                    button type="button" data-width="" aria-pressed="true" { "Full" }
                }
                span.state role="status" {}
                @if live {
                    button type="button" data-restart { "Restart" }
                    a href=(address) target="_blank" { "Open alone" }
                }
            }
            div.stage data-height=(height) { (picture(summary, root, height)) }
        }
    };
    html! {
        h2.quiet #example { "Example" }
        @if let Some(usage) = &entry.item.usage {
            (tabs("Example", &[("Preview", preview), ("Code", rust(usage))]))
        } @else {
            (preview)
        }
    }
}

fn by_hand(item: &Item, root: &str) -> Markup {
    html! {
        ol {
            @if !item.dependencies.is_empty() {
                li {
                    "Add the crates it uses:"
                    (code(&html! {
                        @for (name, version) in &item.dependencies {
                            "cargo add " (name) "@" (version) "\n"
                        }
                    }))
                }
            }
            @if !item.requires.is_empty() {
                li {
                    "Add what it is made with, the same way: "
                    (links(item.requires.iter().map(String::as_str), root)) "."
                }
            }
            li {
                "Copy "
                @for (index, file) in item.files.iter().enumerate() {
                    @if index > 0 { ", " }
                    code { "ui/" (file.path) }
                }
                " from " a href="#source" { "below" } "."
            }
            li { "Declare its module in the " code { "mod.rs" } " beside it." }
        }
    }
}

fn facts(item: &Item, root: &str, users: &[&Summary]) -> Markup {
    html! {
        h2 #needs { "What it needs" }
        dl {
            dt { "Works with" }
            dd { "incular " (item.incular) }
            dt { "Also adds" }
            dd {
                @if item.requires.is_empty() { "nothing" }
                (links(item.requires.iter().map(String::as_str), root))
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
            @if !users.is_empty() {
                dt { "Used by" }
                dd {
                    @if let Some((first, rest)) = users.split_at_checked(8) {
                        (links(first.iter().map(|user| user.name.as_str()), root))
                        @if !rest.is_empty() {
                            details {
                                summary { "and " (rest.len()) " more" }
                                (links(rest.iter().map(|user| user.name.as_str()), root))
                            }
                        }
                    } @else {
                        (links(users.iter().map(|user| user.name.as_str()), root))
                    }
                }
            }
        }
    }
}

fn links<'a>(names: impl Iterator<Item = &'a str>, root: &str) -> Markup {
    html! {
        @for (index, name) in names.enumerate() {
            @if index > 0 { ", " }
            a href={ (root) (address(name)) } { (name) }
        }
    }
}

fn markdown_address(name: &str) -> String {
    format!("components/{name}.md")
}

/// The page as Markdown, to paste into a chat or for programs that read.
pub fn markdown(item: &Item) -> String {
    let Summary {
        name,
        title,
        description,
        ..
    } = &item.summary;
    let mut text = format!(
        "# {title}\n\n{description}\n\n```sh\ncargo incular add {name}\n```\n\n- Works with \
         incular {}\n",
        item.incular
    );
    // Writing to a string cannot fail.
    if !item.requires.is_empty() {
        let _ = writeln!(text, "- Also adds: {}", item.requires.join(", "));
    }
    for (name, version) in &item.dependencies {
        let _ = writeln!(text, "- Needs the crate {name} {version}");
    }
    if let Some(usage) = &item.usage {
        let _ = write!(text, "\n## Example\n\n```rust\n{}\n```\n", usage.trim_end());
    }
    for file in &item.files {
        let _ = write!(
            text,
            "\n## ui/{}\n\n```rust\n{}\n```\n",
            file.path,
            file.content.trim_end()
        );
    }
    text
}
