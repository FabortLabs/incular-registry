//! The page that edits the theme. A script does it.

use super::{Page, Parts, Section, code};
use maud::html;

pub fn themes(live: bool, parts: Parts) -> String {
    let content = html! {
        main #main {
            h1 { "Themes" }
            p.lead {
                "Every component takes its colours from " code { "ui/theme.rs" } ". Change them "
                "here, watch the examples follow, on every page, and copy the file into your app."
            }
            noscript { p { "Editing the theme takes JavaScript." } }
            div.editor #editor hidden {
                form.tokens {
                    fieldset.presets { legend { "Start from" } }
                    label.radius { "Corners " input #radius type="range" min="0" max="20" step="1"; output {} }
                    div.modes role="group" aria-label="Theme to edit" {
                        button type="button" data-edit="light" { "Light" }
                        button type="button" data-edit="dark" { "Dark" }
                    }
                    div #colors {}
                    p #contrast role="status" {}
                    p.actions { button type="reset" { "Reset" } }
                }
                @if live {
                    iframe #sheet title="Examples in this theme" {}
                }
            }
            h2 { "theme.rs" }
            div.long data-long { (code(&html! { span #theme-source {} })) }
        }
    };
    Page {
        section: Some(Section::Themes),
        title: "Themes",
        description: "Edit the colours and corners of every component, and copy the theme.",
        root: "",
        parts,
        script: Some("themes.js"),
        content,
    }
    .render()
}
