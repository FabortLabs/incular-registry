//! The icon libraries that `import-icons` wrote, for the pages about them.

use serde::Deserialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

/// Where the icons are in a registry. `import-icons` writes them there.
pub const DIRECTORY: &str = "v1/icons";

#[derive(Debug, Error)]
pub enum IconsError {
    #[error("cannot read {}; `import-icons` writes it", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("cannot understand {}", path.display())]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
}

/// The icon libraries under the directory `root`, which stays the only place
/// that has the icons: there are too many to keep in memory.
#[derive(Clone, Debug)]
pub struct Icons {
    pub root: PathBuf,
    pub libraries: Vec<Library>,
}

/// One entry of `v1/icons/index.json`.
#[derive(Clone, Debug, Deserialize)]
pub struct Library {
    pub name: String,
    pub title: String,
    pub maker: String,
    pub category: String,
    pub count: usize,
    pub author: Link,
    pub license: Link,
    pub conditions: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Link {
    pub name: String,
    pub url: Option<String>,
}

#[derive(Deserialize)]
struct Index {
    sets: Vec<Library>,
}

impl Icons {
    /// Reads the list of libraries under `root`.
    ///
    /// # Errors
    ///
    /// Fails when `import-icons` did not write any there.
    pub fn load(root: &Path) -> Result<Self, IconsError> {
        let path = root.join(DIRECTORY).join("index.json");
        let text = fs::read(&path).map_err(|source| IconsError::Read {
            path: path.clone(),
            source,
        })?;
        let index: Index =
            serde_json::from_slice(&text).map_err(|source| IconsError::Parse { path, source })?;
        Ok(Self {
            root: root.to_owned(),
            libraries: index.sets,
        })
    }

    /// The number of icons in all libraries.
    #[must_use]
    pub fn count(&self) -> usize {
        self.libraries.iter().map(|library| library.count).sum()
    }

    /// The libraries of each maker, in the order of their first.
    #[must_use]
    pub fn makers(&self) -> Vec<(&str, Vec<&Library>)> {
        let mut makers: Vec<(&str, Vec<&Library>)> = Vec::new();
        for library in &self.libraries {
            match makers.iter_mut().find(|(maker, _)| *maker == library.maker) {
                Some((_, libraries)) => libraries.push(library),
                None => makers.push((&library.maker, vec![library])),
            }
        }
        makers
    }
}
