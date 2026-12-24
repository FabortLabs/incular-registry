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
            assert!(
                usage.contains(&format!("ui::{}::", summary.name))
                    || usage.contains(&format!("{}::", summary.name)),
                "the example of {} uses it",
                summary.name
            );
        }
    }
}

#[test]
fn every_link_between_pages_leads_somewhere() {
    let site = Site::render(&catalog()).expect("the site renders");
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
                let directory = page.rsplit_once('/').map_or("", |(directory, _)| directory);
                let target = match link.strip_prefix("../") {
                    Some(rest) => rest.to_owned(),
                    None if link.starts_with('/') || directory.is_empty() => {
                        link.trim_start_matches('/').to_owned()
                    }
                    None => format!("{directory}/{link}"),
                };
                assert!(site.get(&target).is_some(), "{page} links to {link}");
            }
        }
    }
}
