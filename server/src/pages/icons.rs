//! The icon libraries by maker, and the page of each. Scripts draw the icons.

use super::{Page, Parts, Section, linked_to, shell, thousands};
use crate::extras::{Icons, Library};
use maud::{Markup, html};
use std::collections::BTreeSet;

pub fn icons(icons: &Icons, parts: Parts) -> String {
    let choices =
        |of: fn(&Library) -> &str| -> BTreeSet<&str> { icons.libraries.iter().map(of).collect() };
    let content = html! {
        main #main {
            h1 { "Icons" }
            p.lead {
                (thousands(icons.count())) " icons from " (icons.libraries.len()) " libraries, by "
                "who makes them. Only the icons you add end up in your app, as code."
            }
            (shell("cargo incular add icons/lucide/house"))
            div.search {
                input #search type="search" placeholder="Find an icon in every library"
                    aria-label="Find an icon in every library" hidden;
                (select("category", "Any kind", &choices(|library| &library.category)))
                (select("licence", "Any licence", &choices(|library| &library.license.name)))
                span #status role="status" {}
            }
            div #found hidden {
                (controls())
                div.icons #icons {}
                button #more type="button" hidden { "Show more" }
                (chosen())
            }
            div.makers #makers {
                @for (maker, libraries) in icons.makers() {
                    section {
                        h2 { (maker) }
                        div.libraries {
                            @for library in libraries {
                                a.library href={ (library.name) ".html" } data-library=(library.name)
                                    data-category=(library.category)
                                    data-licence=(library.license.name) {
                                    span.samples aria-hidden="true" {}
                                    strong { (library.title) }
                                    span.about {
                                        (thousands(library.count)) " · " (library.category) " · "
                                        (library.license.name)
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    Page {
        section: Some(Section::Icons),
        title: "Icons",
        description: "Icon libraries by maker. Each icon can be added to an Incular app as code.",
        root: "../",
        parts,
        script: Some("icons.js"),
        content,
    }
    .render()
}

fn select(id: &str, any: &str, choices: &BTreeSet<&str>) -> Markup {
    html! {
        select id=(id) aria-label=(any) hidden {
            option value="" { (any) }
            @for choice in choices { option { (choice) } }
        }
    }
}

/// How the icons look on the page.
fn controls() -> Markup {
    html! {
        div.controls {
            label { "Size " input #size type="range" min="16" max="96" value="32"; output { "32" } }
            label { "Colour " input #color type="color"; }
            button #plain type="button" hidden { "Reset" }
        }
    }
}

/// The icon that was clicked, and what can be copied of it.
fn chosen() -> Markup {
    html! {
        div.chosen #chosen role="status" hidden {
            span.sample {}
            div {
                strong {}
                code {}
            }
            div.tools {
                button type="button" data-take="command" { "Copy command" }
                button type="button" data-take="rust" { "Copy Rust" }
                button type="button" data-take="svg" { "Copy SVG" }
                button type="button" data-take="file" { "Download SVG" }
            }
        }
    }
}

pub fn library(library: &Library, parts: Parts) -> String {
    let content = html! {
        main #main {
            p.group { a href="index.html" { "Icons" } }
            h1 { (library.title) }
            p.lead { (thousands(library.count)) " icons" }
            dl {
                dt { "Made by" }
                dd { (linked_to(&library.author)) }
                dt { "Licence" }
                dd {
                    (linked_to(&library.license))
                    @if let Some(conditions) = &library.conditions { ". " (conditions) }
                }
            }
            noscript { p { "Seeing the icons takes JavaScript." } }
            div.search {
                input #search type="search" placeholder="Find an icon" aria-label="Find an icon" hidden;
                span #status role="status" {}
            }
            (controls())
            div.icons #icons data-library=(library.name) {}
            button #more type="button" hidden { "Show more" }
            (chosen())
        }
    };
    Page {
        section: Some(Section::Icons),
        title: &library.title,
        description: &format!(
            "{} icons by {}, to add to an Incular app as code.",
            thousands(library.count),
            library.author.name
        ),
        root: "../",
        parts,
        script: Some("icons.js"),
        content,
    }
    .render()
}
