//! Reads the component package and checks that it can be published.
//!
//! The sources are the only description of an item: its summary is its module
//! documentation, and what it requires is what it imports.

use crate::{
    schema::{self, File, Item, Kind, Summary},
    source::{Source, SourceError},
};
use semver::VersionReq;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

/// The themes every component has a preview image of.
pub const THEMES: [&str; 2] = ["light", "dark"];

/// Everything the registry publishes, before it is rendered to files.
#[derive(Clone, Debug)]
pub struct Catalog {
    /// Sorted by name.
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub item: Item,
    /// PNG images in the order of [`THEMES`]; none for a foundation.
    pub previews: Vec<Vec<u8>>,
}

#[derive(Debug, Error)]
pub enum CatalogError {
    #[error("cannot read {}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("cannot understand {}", path.display())]
    Manifest {
        path: PathBuf,
        source: toml::de::Error,
    },
    #[error("{} does not depend on a version of incular", path.display())]
    NoIncular { path: PathBuf },
    #[error("{} has an invalid version requirement for {name}", path.display())]
    Requirement {
        path: PathBuf,
        name: String,
        source: semver::Error,
    },
    #[error("cannot publish {}", path.display())]
    Source { path: PathBuf, source: SourceError },
    #[error("{0:?} is not a snake_case module name")]
    Name(String),
    #[error("{item} uses `super::{missing}`, which is not in the registry")]
    MissingItem { item: String, missing: String },
    #[error("{item} uses the crate {missing}, which the components do not depend on")]
    MissingCrate { item: String, missing: String },
    #[error("there is a preview of {0}, which is not in the registry")]
    OrphanPreview(String),
    #[error("mod.rs does not declare {0}, so nothing compiles it")]
    Undeclared(String),
}

/// The part of the component package's manifest the registry needs.
#[derive(Deserialize)]
struct Manifest {
    dependencies: BTreeMap<String, Dependency>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Dependency {
    Version(String),
    Detailed { version: Option<String> },
}

impl Dependency {
    fn version(&self) -> Option<&str> {
        match self {
            Self::Version(version) => Some(version),
            Self::Detailed { version } => version.as_deref(),
        }
    }
}

impl Catalog {
    /// Reads the component package in `package`.
    ///
    /// # Errors
    ///
    /// Says which file or item cannot be published, and why.
    pub fn load(package: &Path) -> Result<Self, CatalogError> {
        let requirements = requirements(&package.join("Cargo.toml"))?;
        let incular = requirements
            .get("incular")
            .ok_or_else(|| CatalogError::NoIncular {
                path: package.join("Cargo.toml"),
            })?;
        let sources = modules(&package.join("src/ui"))?;
        let mut usages = modules(&package.join("src/previews"))?;
        let declared = read(&package.join("src/ui/mod.rs"))?;

        let mut entries = Vec::new();
        for (name, (path, content)) in &sources {
            if !declared
                .lines()
                .any(|line| line.trim() == format!("pub mod {name};"))
            {
                return Err(CatalogError::Undeclared(name.clone()));
            }
            let source = Source::parse(content).map_err(|source| CatalogError::Source {
                path: path.clone(),
                source,
            })?;
            if let Some(missing) = source
                .siblings
                .iter()
                .find(|sibling| !sources.contains_key(*sibling))
            {
                return Err(CatalogError::MissingItem {
                    item: name.clone(),
                    missing: missing.clone(),
                });
            }
            let usage = usages.remove(name).map(|(_, content)| content);
            entries.push(Entry {
                previews: match usage {
                    Some(_) => previews(package, name)?,
                    None => Vec::new(),
                },
                item: Item {
                    schema: schema::VERSION,
                    summary: Summary {
                        name: name.clone(),
                        title: title(name),
                        description: source.summary,
                        kind: if usage.is_some() {
                            Kind::Component
                        } else {
                            Kind::Foundation
                        },
                    },
                    incular: incular.clone(),
                    requires: source.siblings.into_iter().collect(),
                    dependencies: dependencies(name, source.crates, &requirements)?,
                    files: vec![File {
                        path: format!("{name}.rs"),
                        sha256: sha256(content.as_bytes()),
                        content: content.clone(),
                    }],
                    usage,
                },
            });
        }
        if let Some(orphan) = usages.into_keys().next() {
            return Err(CatalogError::OrphanPreview(orphan));
        }
        Ok(Self { entries })
    }
}

/// The version requirements of the package's dependencies, by crate name as
/// source code spells it.
fn requirements(path: &Path) -> Result<BTreeMap<String, String>, CatalogError> {
    let manifest: Manifest =
        toml::from_str(&read(path)?).map_err(|source| CatalogError::Manifest {
            path: path.to_owned(),
            source,
        })?;
    let mut requirements = BTreeMap::new();
    for (name, dependency) in manifest.dependencies {
        let Some(version) = dependency.version() else {
            continue;
        };
        VersionReq::parse(version).map_err(|source| CatalogError::Requirement {
            path: path.to_owned(),
            name: name.clone(),
            source,
        })?;
        requirements.insert(name, version.to_owned());
    }
    Ok(requirements)
}

/// The requirements of the crates an item uses, by package name.
fn dependencies(
    item: &str,
    crates: impl IntoIterator<Item = String>,
    requirements: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, CatalogError> {
    crates
        .into_iter()
        .filter(|used| used != "incular")
        .map(|used| {
            requirements
                .iter()
                .find(|(name, _)| name.replace('-', "_") == used)
                .map(|(name, version)| (name.clone(), version.clone()))
                .ok_or_else(|| CatalogError::MissingCrate {
                    item: item.to_owned(),
                    missing: used,
                })
        })
        .collect()
}

/// The modules in `directory` other than `mod.rs`: path and source by name.
fn modules(directory: &Path) -> Result<BTreeMap<String, (PathBuf, String)>, CatalogError> {
    let unreadable = |source| CatalogError::Read {
        path: directory.to_owned(),
        source,
    };
    let mut modules = BTreeMap::new();
    for entry in fs::read_dir(directory).map_err(unreadable)? {
        let path = entry.map_err(unreadable)?.path();
        let name = path
            .file_stem()
            .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
        if path.extension().is_none_or(|extension| extension != "rs") || name == "mod" {
            continue;
        }
        if !is_module_name(&name) {
            return Err(CatalogError::Name(name));
        }
        let content = read(&path)?;
        modules.insert(name, (path, content));
    }
    Ok(modules)
}

fn is_module_name(name: &str) -> bool {
    name.starts_with(|first: char| first.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Reads a text file with the line endings a digest can rely on.
fn read(path: &Path) -> Result<String, CatalogError> {
    fs::read_to_string(path)
        .map(|content| content.replace("\r\n", "\n"))
        .map_err(|source| CatalogError::Read {
            path: path.to_owned(),
            source,
        })
}

fn previews(package: &Path, name: &str) -> Result<Vec<Vec<u8>>, CatalogError> {
    THEMES
        .iter()
        .map(|theme| {
            let path = package.join("previews").join(format!("{name}-{theme}.png"));
            fs::read(&path).map_err(|source| CatalogError::Read { path, source })
        })
        .collect()
}

/// `radio_group` as "Radio group".
fn title(name: &str) -> String {
    let words = name.replace('_', " ");
    let mut letters = words.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

/// The digest of `content` in lowercase hexadecimal.
#[must_use]
pub fn sha256(content: &[u8]) -> String {
    use std::fmt::Write;
    Sha256::digest(content)
        .iter()
        .fold(String::with_capacity(64), |mut digest, byte| {
            // Writing to a string cannot fail.
            let _ = write!(digest, "{byte:02x}");
            digest
        })
}
