//! Every file the registry publishes, ready to serve or write to disk.

use crate::{
    catalog::{Catalog, Entry, THEMES, sha256},
    icons::Icons,
    pages,
    schema::{self, Index},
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
    /// The directory with the icons, which are served from there.
    pub(crate) icons: Option<PathBuf>,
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

impl Site {
    /// Makes every file from the catalog, and the pages about `icons`.
    ///
    /// # Errors
    ///
    /// Fails when an item cannot be written as JSON.
    pub fn render(catalog: &Catalog, icons: Option<&Icons>) -> Result<Self, SiteError> {
        let mut site = Self {
            files: BTreeMap::new(),
            icons: icons.map(|icons| icons.root.clone()),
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
        site.add(
            "index.html".into(),
            HTML,
            pages::index(catalog, icons).into_bytes(),
        );
        site.add("404.html".into(), HTML, pages::not_found().into_bytes());
        site.add(
            "style.css".into(),
            "text/css; charset=utf-8",
            include_bytes!("style.css").to_vec(),
        );
        for Entry { item, previews } in &catalog.entries {
            let name = &item.summary.name;
            site.add_json(format!("v1/items/{name}.json"), item)?;
            site.add(
                format!("items/{name}.html"),
                HTML,
                pages::item(item).into_bytes(),
            );
            for (theme, image) in THEMES.iter().zip(previews) {
                site.add(
                    format!("previews/{name}-{theme}.png"),
                    "image/png",
                    image.clone(),
                );
            }
        }
        if let Some(icons) = icons {
            site.add_icon_pages(icons);
        }
        Ok(site)
    }

    fn add_icon_pages(&mut self, icons: &Icons) {
        self.add(
            "icons.js".into(),
            "text/javascript; charset=utf-8",
            include_bytes!("icons.js").to_vec(),
        );
        self.add(
            "icons/index.html".into(),
            HTML,
            pages::icons(icons).into_bytes(),
        );
        for library in &icons.libraries {
            self.add(
                format!("icons/{}.html", library.name),
                HTML,
                pages::library(library).into_bytes(),
            );
        }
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
