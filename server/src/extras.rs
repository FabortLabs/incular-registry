//! What other programs add to the site: the icon libraries that
//! `import-icons` wrote, and the examples that `wasm-bindgen` did.

use serde::Deserialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

/// Where the icons are in a registry. `import-icons` writes them there.
pub const ICONS: &str = "v1/icons";
/// Where the module with the live examples is.
pub const DEMO: &str = "demo";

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

/// What the directory `root` has besides the components. It stays there: it is
/// too much to keep in memory.
#[derive(Clone, Debug, Default)]
pub struct Extras {
    pub root: PathBuf,
    pub icons: Option<Icons>,
    /// Whether the components' examples can run in the browser.
    pub live: bool,
}

impl Extras {
    /// Finds what there is in `root`.
    ///
    /// # Errors
    ///
    /// Fails when there are icons, but not as `import-icons` writes them.
    pub fn find(root: &Path) -> Result<Self, IconsError> {
        Ok(Self {
            icons: root
                .join(ICONS)
                .is_dir()
                .then(|| Icons::load(root))
                .transpose()?,
            live: root.join(DEMO).join("demo.js").is_file(),
            root: root.to_owned(),
        })
    }
}

/// The icon libraries.
#[derive(Clone, Debug)]
pub struct Icons {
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
    fn load(root: &Path) -> Result<Self, IconsError> {
        let path = root.join(ICONS).join("index.json");
        let text = fs::read(&path).map_err(|source| IconsError::Read {
            path: path.clone(),
            source,
        })?;
        let index: Index =
            serde_json::from_slice(&text).map_err(|source| IconsError::Parse { path, source })?;
        Ok(Self {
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
