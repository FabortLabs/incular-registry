//! Every file the registry publishes, ready to serve or write to disk.

use crate::{
    catalog::{Catalog, THEMES, sha256},
    extras::Extras,
    pages::{self, Parts},
    schema::{self, Index},
    theme::Themes,
    usage::MAIN,
};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

/// The files of the registry by path, such as `v1/index.json`.
#[derive(Clone, Debug)]
pub struct Site {
    files: BTreeMap<String, Asset>,
    /// The directory with the icons and live examples, which are served from
    /// there.
    pub(crate) extras: PathBuf,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Asset {
    pub content_type: &'static str,
    pub body: Vec<u8>,
    /// The digest of `body`, which changes when the file does.
    pub sha256: String,
}

#[derive(Debug, Error)]
pub enum SiteError {
    #[error("cannot encode {path}")]
    Encode {
        path: String,
        source: serde_json::Error,
    },
    #[error("cannot write {}", path.display())]
    Write { path: PathBuf, source: io::Error },
}

const HTML: &str = "text/html; charset=utf-8";
const JSON: &str = "application/json";
const CSS: &str = "text/css; charset=utf-8";
const JAVASCRIPT: &str = "text/javascript; charset=utf-8";
const MARKDOWN: &str = "text/markdown; charset=utf-8";
const SVG: &str = "image/svg+xml";
const FONT: &str = "font/woff2";
const TEXT: &str = "text/plain; charset=utf-8";

/// The files that are the same for every registry.
const ASSETS: [(&str, &str, &[u8]); 17] = [
    ("style.css", CSS, include_bytes!("assets/style.css")),
    (
        "fonts/inter.woff2",
        FONT,
        include_bytes!("assets/fonts/inter.woff2"),
    ),
    (
        "fonts/inter.txt",
        TEXT,
        include_bytes!("assets/fonts/inter.txt"),
    ),
    (
        "fonts/jetbrains-mono.woff2",
        FONT,
        include_bytes!("assets/fonts/jetbrains-mono.woff2"),
    ),
    (
        "fonts/jetbrains-mono.txt",
        TEXT,
        include_bytes!("assets/fonts/jetbrains-mono.txt"),
    ),
    ("icon.svg", SVG, include_bytes!("assets/icon.svg")),
    ("theme.js", JAVASCRIPT, include_bytes!("assets/theme.js")),
    ("site.js", JAVASCRIPT, include_bytes!("assets/site.js")),
    (
        "examples.js",
        JAVASCRIPT,
        include_bytes!("assets/examples.js"),
    ),
    (
        "palette.js",
        JAVASCRIPT,
        include_bytes!("assets/palette.js"),
    ),
    (
        "drawing.js",
        JAVASCRIPT,
        include_bytes!("assets/drawing.js"),
    ),
    ("icons.js", JAVASCRIPT, include_bytes!("assets/icons.js")),
    ("themes.js", JAVASCRIPT, include_bytes!("assets/themes.js")),
    ("live.js", JAVASCRIPT, include_bytes!("assets/live.js")),
    ("live.css", CSS, include_bytes!("assets/live.css")),
    ("live.html", HTML, include_bytes!("assets/live.html")),
    // Keeps GitHub Pages from looking for a Jekyll site.
    (".nojekyll", TEXT, b""),
];

/// One entry of `search.json`.
#[derive(Serialize)]
struct Found<'a> {
    title: &'a str,
    /// What to add it with, for a component.
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<&'a str>,
    description: String,
    url: String,
}

impl Site {
    /// Makes every file from the catalog, and the pages about the `extras`.
    /// `base` is the address the site will have, ending with a slash; without
    /// one it is at the top of its host.
    ///
    /// # Errors
    ///
    /// Fails when an item cannot be written as JSON.
    pub fn render(catalog: &Catalog, extras: &Extras, base: &str) -> Result<Self, SiteError> {
        let mut site = Self {
            files: BTreeMap::new(),
            extras: extras.root.clone(),
        };
        let index = Index {
            schema: schema::VERSION,
            groups: catalog.groups.clone(),
            items: catalog
                .entries
                .iter()
                .map(|entry| entry.item.summary.clone())
                .collect(),
        };
        site.add_json("v1/index.json".into(), &index)?;
        for (path, content_type, body) in ASSETS {
            site.add(path.into(), content_type, body.to_vec());
        }
        let themes = catalog
            .entries
            .iter()
            .find(|entry| entry.item.summary.name == "theme")
            .and_then(|entry| Themes::read(&entry.item.files.first()?.content));
        let parts = Parts {
            icons: extras.icons.is_some(),
            themes: themes.is_some(),
        };
        if let Some(themes) = themes {
            site.add_json("theme.json".into(), &themes)?;
            site.add_page("themes.html", pages::themes(extras.live, parts));
        }
        site.add_page("index.html", pages::home(catalog, extras, parts));
        site.add_page("docs.html", pages::docs(catalog, base, parts));
        site.add_page("404.html", pages::not_found(path_of(base), parts));
        site.add_page("components/index.html", pages::components(catalog, parts));
        site.add(
            "llms.txt".into(),
            TEXT,
            pages::llms(catalog, base).into_bytes(),
        );
        for entry in &catalog.entries {
            let item = &entry.item;
            let name = &item.summary.name;
            site.add_json(format!("v1/items/{name}.json"), item)?;
            site.add_page(
                &format!("components/{name}.html"),
                pages::component(catalog, entry, extras.live, parts),
            );
            site.add(
                format!("components/{name}.md"),
                MARKDOWN,
                pages::markdown(entry).into_bytes(),
            );
            let examples = item.examples.iter().zip(&entry.examples);
            let images = examples
                .map(|(example, images)| (format!("{name}.{}", example.name), images))
                .chain([
                    (name.clone(), &entry.previews),
                    (format!("{name}.{MAIN}"), &entry.closed),
                ]);
            for (name, images) in images {
                for (theme, image) in THEMES.iter().zip(images) {
                    site.add(
                        format!("previews/{name}-{theme}.png"),
                        "image/png",
                        image.clone(),
                    );
                }
            }
        }
        if let Some(icons) = &extras.icons {
            site.add_page("icons/index.html", pages::icons(icons, parts));
            for library in &icons.libraries {
                site.add_page(
                    &format!("icons/{}.html", library.name),
                    pages::library(library, parts),
                );
            }
        }
        site.add_json("search.json".into(), &found(catalog, extras))?;
        Ok(site)
    }

    fn add_page(&mut self, path: &str, page: String) {
        self.add(path.to_owned(), HTML, page.into_bytes());
    }

    fn add_json(&mut self, path: String, value: &impl Serialize) -> Result<(), SiteError> {
        let body = serde_json::to_vec(value).map_err(|source| SiteError::Encode {
            path: path.clone(),
            source,
        })?;
        self.add(path, JSON, body);
        Ok(())
    }

    fn add(&mut self, path: String, content_type: &'static str, body: Vec<u8>) {
        let sha256 = sha256(&body);
        self.files.insert(
            path,
            Asset {
                content_type,
                body,
                sha256,
            },
        );
    }

    #[must_use]
    pub fn get(&self, path: &str) -> Option<&Asset> {
        self.files.get(path)
    }

    /// The paths of all files, sorted.
    pub fn paths(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// Writes the files under `directory`, for any static file host. Files
    /// already there that the registry does not have are left alone.
    ///
    /// # Errors
    ///
    /// Names the file that could not be written.
    pub fn write(&self, directory: &Path) -> Result<(), SiteError> {
        for (path, asset) in &self.files {
            let path = directory.join(path);
            let written = path
                .parent()
                .map_or(Ok(()), fs::create_dir_all)
                .and_then(|()| fs::write(&path, &asset.body));
            written.map_err(|source| SiteError::Write { path, source })?;
        }
        Ok(())
    }
}

/// What the site's search finds, besides icons.
fn found<'a>(catalog: &'a Catalog, extras: &'a Extras) -> Vec<Found<'a>> {
    let components = catalog.entries.iter().map(|entry| {
        let summary = &entry.item.summary;
        Found {
            title: &summary.title,
            name: Some(&summary.name),
            description: summary.description.clone(),
            url: format!("components/{}.html", summary.name),
        }
    });
    let libraries = extras.icons.iter().flat_map(|icons| {
        icons.libraries.iter().map(|library| Found {
            title: &library.title,
            name: None,
            description: format!("{} icons by {}", library.count, library.maker),
            url: format!("icons/{}.html", library.name),
        })
    });
    components.chain(libraries).collect()
}

/// The path in an address, such as `/registry/`.
fn path_of(base: &str) -> &str {
    let host = base.split_once("://").map_or(base, |(_, host)| host);
    host.find('/').map_or("/", |at| &host[at..])
}
