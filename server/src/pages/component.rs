//! The page of one component, also as Markdown.

use super::{
    Page, Parts, REPOSITORY, Section, address, code, contents, linked, picture, root_of, rust,
    shell, side, tabs,
};
use crate::{
    api::Offer,
    catalog::{Catalog, Entry, USUAL, size, split_name},
    highlight,
    schema::{Example, Item, Summary},
    usage::MAIN,
};
use maud::{Markup, html};
use std::{collections::BTreeSet, fmt::Write as _};

pub fn component(catalog: &Catalog, entry: &Entry, live: bool, parts: Parts) -> String {
    let item = &entry.item;
    let Summary {
        name,
        title,
        description,
        kind,
    } = &item.summary;
    let root = root_of(name);
    let group = split_name(name).0.and_then(|group| {
        catalog
            .groups
            .iter()
            .find(|candidate| candidate.name == group)
    });
    let siblings: Vec<&Summary> = catalog
        .entries
        .iter()
        .map(|entry| &entry.item.summary)
        .filter(|summary| {
            split_name(&summary.name).0 == split_name(name).0 && summary.kind == *kind
        })
        .collect();
    let users: Vec<&Summary> = catalog
        .entries
        .iter()
        .filter(|entry| entry.item.requires.contains(name))
        .map(|entry| &entry.item.summary)
        .collect();
    // A whole window needs the room of the list of contents.
    let wide = entry.size()[0] > USUAL[0];
    let content = html! {
        div.columns.with-contents[!wide] {
            (side(catalog, root, Some(name)))
            main #main {
                div.heading {
                    div {
                        @if let Some(group) = group {
                            p.group {
                                a href={ (root) "components/index.html#" (group.name) } { (group.title) }
                            }
                        }
                        h1 { (title) }
                        p.lead { (description) }
                    }
                    (tools(&siblings, name, root))
                }
                @if let Some(usage) = &item.usage { (main_example(entry, usage, root, live)) }
                h2 #installation { "Installation" }
                (tabs("Ways to add it", &[
                    ("Command", shell(&format!("cargo incular add {name}"))),
                    ("Manual", by_hand(item, root)),
                ]))
                @if !item.examples.is_empty() {
                    h2 #examples { "Examples" }
                    @for (example, images) in item.examples.iter().zip(&entry.examples) {
                        (one_example(&item.summary, example, size(images), root, live))
                    }
                }
                @if !entry.offers.is_empty() {
                    h2 #api { "API reference" }
                    @for offer in &entry.offers { (reference(offer)) }
                }
                (facts(item, root, &users))
                h2 #source { "Source" }
                @for file in &item.files {
                    div.file { "src/ui/" (file.path) }
                    div.long data-long { (rust(&file.content)) }
                }
                @if let Some(group) = group {
                    h2 #origin { "Licence" }
                    p { (linked(&group.description)) }
                    p { "The licence's notice is at the end of the source, where it has to stay." }
                }
                (neighbours(&siblings, name, root))
            }
            @if !wide { (contents(&sections(entry))) }
        }
    };
    Page {
        section: Some(Section::Components),
        title,
        description,
        root,
        parts,
        script: None,
        content,
    }
    .render()
}

/// The items before and after the one called `name`.
fn around<'a>(siblings: &[&'a Summary], name: &str) -> (Option<&'a Summary>, Option<&'a Summary>) {
    let at = siblings.iter().position(|summary| summary.name == name);
    let previous = at.and_then(|at| siblings.get(at.checked_sub(1)?));
    let next = at.and_then(|at| siblings.get(at + 1));
    (previous.copied(), next.copied())
}

/// What can be done with the page, beside its title.
fn tools(siblings: &[&Summary], name: &str, root: &str) -> Markup {
    let (previous, next) = around(siblings, name);
    html! {
        div.tools {
            button type="button" data-copy-page={ (root) (markdown_address(name)) } hidden {
                "Copy page"
            }
            a.button href={ (root) (markdown_address(name)) } { "Markdown" }
            a.button href={ (REPOSITORY) "/blob/master/components/src/ui/" (name) ".rs" } { "GitHub" }
            @if let Some(summary) = previous {
                a.button href={ (root) (address(&summary.name)) } aria-label={ "Previous: " (summary.title) } { "←" }
            }
            @if let Some(summary) = next {
                a.button href={ (root) (address(&summary.name)) } aria-label={ "Next: " (summary.title) } { "→" }
            }
        }
    }
}

fn neighbours(siblings: &[&Summary], name: &str, root: &str) -> Markup {
    let (previous, next) = around(siblings, name);
    html! {
        nav.steps aria-label="Neighbours" {
            @if let Some(summary) = previous {
                a.button rel="prev" href={ (root) (address(&summary.name)) } { "← " (summary.title) }
            }
            span {}
            @if let Some(summary) = next {
                a.button rel="next" href={ (root) (address(&summary.name)) } { (summary.title) " →" }
            }
        }
    }
}

fn sections(entry: &Entry) -> Vec<(String, String, bool)> {
    let item = &entry.item;
    let outer = |id: &str, title: &str| (id.to_owned(), title.to_owned(), false);
    let mut sections = vec![outer("installation", "Installation")];
    if !item.examples.is_empty() {
        sections.push(outer("examples", "Examples"));
        let examples = item.examples.iter();
        sections.extend(examples.map(|example| (anchor(example), example.title.clone(), true)));
    }
    if !entry.offers.is_empty() {
        sections.push(outer("api", "API reference"));
    }
    sections.push(outer("dependencies", "Dependencies"));
    sections.push(outer("source", "Source"));
    if split_name(&item.summary.name).0.is_some() {
        sections.push(outer("origin", "Licence"));
    }
    sections
}

/// The id of an example, which nothing else on the page has.
fn anchor(example: &Example) -> String {
    format!("example-{}", example.name.replace('_', "-"))
}

fn main_example(entry: &Entry, usage: &str, root: &str, live: bool) -> Markup {
    let summary = &entry.item.summary;
    // It opens when someone tries it. A picture shows what is inside.
    let image = if live && !entry.closed.is_empty() {
        format!("{}.{MAIN}", summary.name)
    } else {
        summary.name.clone()
    };
    preview(&Shown {
        address: &summary.name,
        image: &image,
        title: &summary.title,
        size: entry.size(),
        code: usage,
        root,
        live,
    })
}

fn one_example(
    summary: &Summary,
    example: &Example,
    size: [u32; 2],
    root: &str,
    live: bool,
) -> Markup {
    let name = format!("{}.{}", summary.name, example.name);
    let id = anchor(example);
    html! {
        section.example {
            h3 id=(id) { a href={ "#" (id) } { (example.title) } }
            @if !example.description.is_empty() { p { (highlight::prose(&example.description)) } }
            (preview(&Shown {
                address: &name,
                image: &name,
                title: &format!("{}, {}", summary.title, example.title.to_lowercase()),
                size,
                code: &example.code,
                root,
                live,
            }))
        }
    }
}

/// An example on the page.
struct Shown<'a> {
    /// What the live page calls it.
    address: &'a str,
    /// The name of its image.
    image: &'a str,
    title: &'a str,
    size: [u32; 2],
    code: &'a str,
    root: &'a str,
    live: bool,
}

/// An example with its code below.
fn preview(shown: &Shown<'_>) -> Markup {
    let address = format!("{}live.html?show={}", shown.root, shown.address);
    html! {
        div.preview data-live=[shown.live.then_some(&address)] data-title=(shown.title) {
            div.stage data-height=(shown.size[1]) {
                (picture(shown.image, &format!("{} example", shown.title), shown.root, shown.size))
                @if shown.live {
                    div.corner hidden {
                        span.state role="status" {}
                        button type="button" data-run { "Run" }
                        a.button href=(address) target="_blank" aria-label="Open in a new tab" { "↗" }
                    }
                }
            }
            div.long data-long { (rust(shown.code)) }
        }
        @if let Some(command) = icons(shown.code) {
            p.example-icons { "Its icons: " code { (command) } }
        }
    }
}

/// The command for the icons that an example uses, such as `lucide::HOUSE`.
fn icons(code: &str) -> Option<String> {
    let names: BTreeSet<String> = code
        .split("lucide::")
        .skip(1)
        .map(|rest| {
            rest.chars()
                .take_while(|letter| matches!(letter, 'A'..='Z' | '0'..='9' | '_'))
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .map(|name| format!(" icons/lucide/{}", name.to_lowercase().replace('_', "-")))
        .collect();
    (!names.is_empty())
        .then(|| format!("cargo incular add{}", names.into_iter().collect::<String>()))
}

/// A type or function and what it has.
fn reference(offer: &Offer) -> Markup {
    html! {
        section.offer {
            h3 { code { (offer.name) } }
            @if !offer.description.is_empty() { p { (highlight::prose(&offer.description)) } }
            @if !offer.parts.is_empty() {
                ul.parts {
                    @for part in &offer.parts {
                        li {
                            pre.code { code { (highlight::rust(&part.code)) } }
                            @if !part.description.is_empty() {
                                p { (highlight::prose(&part.description)) }
                            }
                        }
                    }
                }
            }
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
                " from the " a href="#source" { "source" } " below."
            }
            li { "Declare its module in the " code { "mod.rs" } " beside it." }
        }
    }
}

fn facts(item: &Item, root: &str, users: &[&Summary]) -> Markup {
    html! {
        h2 #dependencies { "Dependencies" }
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

fn note_icons(text: &mut String, code: &str) {
    if let Some(command) = icons(code) {
        let _ = write!(text, "\nIts icons: `{command}`\n");
    }
}

/// The page as Markdown, to paste into a chat or for programs that read.
pub fn markdown(entry: &Entry) -> String {
    let item = &entry.item;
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
        let _ = write!(text, "\n## Usage\n\n```rust\n{}\n```\n", usage.trim_end());
        note_icons(&mut text, usage);
    }
    if !item.examples.is_empty() {
        text.push_str("\n## Examples\n");
    }
    for example in &item.examples {
        let _ = write!(text, "\n### {}\n\n", example.title);
        if !example.description.is_empty() {
            let _ = write!(text, "{}\n\n", highlight::unlinked(&example.description));
        }
        let _ = write!(text, "```rust\n{}\n```\n", example.code.trim_end());
        note_icons(&mut text, &example.code);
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
