//! The components in this repository, as they will be published.

use incular_registry::{Catalog, Site, schema::Kind};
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
    let site = Site::render(&catalog(), None).expect("the site renders");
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
                assert!(site.get(&target).is_some(), "{page} links to {link}");
            }
        }
    }
}
