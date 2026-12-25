//! The components in this repository, as they will be published.

use incular_registry::{Catalog, Extras, Site, highlight, schema::Kind, theme::Themes};
use std::path::Path;

fn catalog() -> Catalog {
    let package = Path::new(env!("CARGO_MANIFEST_DIR")).join("../components");
    Catalog::load(&package).expect("the components can be published")
}

#[test]
fn every_component_has_a_description_and_an_example() {
    for entry in catalog().entries {
        let summary = &entry.item.summary;
        assert!(summary.description.ends_with('.'), "{}", summary.name);
        if summary.kind == Kind::Component {
            let usage = entry.item.usage.unwrap_or_default();
            for module in summary.name.split('/') {
                assert!(
                    usage.contains(&format!("{module}::")),
                    "the example of {} uses it",
                    summary.name
                );
            }
        }
    }
}

#[test]
fn every_link_between_pages_leads_somewhere() {
    let site = Site::render(&catalog(), &Extras::default(), "").expect("the site renders");
    let pages: Vec<&str> = site
        .paths()
        .filter(|path| Path::new(path).extension().is_some_and(|end| end == "html"))
        .collect();
    for page in pages {
        let asset = site.get(page).expect("a listed file exists");
        let html = String::from_utf8_lossy(&asset.body);
        // Sources are escaped, so a quote only ends a real attribute.
        for attribute in ["href=\"", "src=\"", "srcset=\""] {
            for link in html.split(attribute).skip(1) {
                let link = link.split('"').next().unwrap_or_default();
                if link.starts_with("https://") {
                    continue;
                }
                let (link, id) = link.split_once('#').unwrap_or((link, ""));
                if link.is_empty() {
                    assert!(html.contains(&format!("id=\"{id}\"")), "{page} has no {id}");
                    continue;
                }
                let mut target: Vec<&str> = page.split('/').collect();
                target.pop();
                if link.starts_with('/') {
                    target.clear();
                }
                for part in link.split('/').filter(|part| !part.is_empty()) {
                    if part == ".." {
                        target.pop();
                    } else {
                        target.push(part);
                    }
                }
                let target = target.join("/");
                let target = site.get(&target);
                let target = target.unwrap_or_else(|| panic!("{page} links to {link}"));
                assert!(
                    id.is_empty()
                        || String::from_utf8_lossy(&target.body).contains(&format!("id=\"{id}\"")),
                    "{page} links to {link}#{id}"
                );
            }
        }
    }
}

#[test]
fn the_theme_can_be_edited() {
    let catalog = catalog();
    let theme = catalog
        .entries
        .iter()
        .find(|entry| entry.item.summary.name == "theme")
        .expect("the theme");
    let source = &theme.item.files[0].content;
    let themes = Themes::read(source).expect("two themes");
    assert_eq!(themes.tokens.len(), source.matches(": hex(0x").count() / 2);
    assert!(themes.tokens.iter().any(|token| token == "primary"));
}

#[test]
fn marking_up_a_source_keeps_its_text() {
    for entry in catalog().entries {
        for file in &entry.item.files {
            let html = highlight::rust(&file.content).0;
            let text: String = html
                .split('<')
                .enumerate()
                .map(|(index, part)| match part.split_once('>') {
                    Some((_, text)) if index > 0 => text,
                    _ => part,
                })
                .collect();
            let text = text
                .replace("&lt;", "<")
                .replace("&gt;", ">")
                .replace("&quot;", "\"")
                .replace("&amp;", "&");
            assert!(text == file.content, "{}", file.path);
        }
    }
}
