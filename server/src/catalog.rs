//! Reads the component package and checks that it can be published.
//!
//! The sources are the only description of an item: its summary is its module
//! documentation, and what it requires is what it imports.

use crate::{
    api::{Offer, offers},
    schema::{self, File, Group, Item, Kind, Summary},
    source::{Source, SourceError},
    usage::{MAIN, Usage},
};
use semver::VersionReq;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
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
    pub groups: Vec<Group>,
    /// Sorted by name; those outside a group come first.
    pub entries: Vec<Entry>,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub item: Item,
    /// PNG images in the order of [`THEMES`]; none for a foundation.
    pub previews: Vec<Vec<u8>>,
    /// The main example before anything is opened, if it opens something.
    pub closed: Vec<Vec<u8>>,
    /// The images of each of the item's examples.
    pub examples: Vec<Vec<Vec<u8>>>,
    pub offers: Vec<Offer>,
}

impl Entry {
    /// How high the main example is at the width of its images, 480 pixels.
    #[must_use]
    pub fn height(&self) -> u32 {
        height(&self.previews)
    }
}

/// How high an example is, from its images.
#[must_use]
pub fn height(images: &[Vec<u8>]) -> u32 {
    const WIDTH: u32 = 480;
    const USUAL: u32 = 300;
    images
        .first()
        .and_then(|image| png_size(image))
        .and_then(|(width, height)| (height * WIDTH).checked_div(width))
        .unwrap_or(USUAL)
}

/// The width and height that the start of a PNG file gives.
fn png_size(image: &[u8]) -> Option<(u32, u32)> {
    let sizes = image.strip_prefix(b"\x89PNG\r\n\x1a\n")?.get(8..16)?;
    let (width, height) = sizes.split_first_chunk::<4>()?;
    Some((
        u32::from_be_bytes(*width),
        u32::from_be_bytes(*height.first_chunk()?),
    ))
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
    #[error("{item} uses {missing}, which is not in the registry")]
    MissingItem { item: String, missing: String },
    #[error("{item} uses the crate {missing}, which the components do not depend on")]
    MissingCrate { item: String, missing: String },
    #[error("there is a preview of {0}, which is not in the registry")]
    OrphanPreview(String),
    #[error("no mod.rs declares {0}, so nothing compiles it")]
    Undeclared(String),
    #[error("a group cannot be called {0}: that is where icons are")]
    Reserved(String),
    #[error("the documentation of {0} needs its title, a blank line and a description")]
    Group(String),
}

/// `icons/lucide/house` is an icon, not a component.
const ICONS: &str = "icons";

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
        let ui = package.join("src/ui");
        let previews = package.join("src/previews");
        let mut sources = modules(&ui, None)?;
        let mut usages = modules(&previews, None)?;
        let mut groups = Vec::new();
        for name in directories(&ui)? {
            if name == ICONS {
                return Err(CatalogError::Reserved(name));
            }
            groups.push(group(&ui, &name)?);
            sources.extend(modules(&ui.join(&name), Some(&name))?);
            if previews.join(&name).is_dir() {
                usages.extend(modules(&previews.join(&name), Some(&name))?);
            }
        }

        let names: BTreeSet<&str> = groups.iter().map(|group| group.name.as_str()).collect();
        let mut entries = Vec::new();
        for (name, (path, content)) in &sources {
            let usage = usages
                .remove(name)
                .map(|(path, content)| {
                    Usage::parse(&content).map_err(|source| CatalogError::Source { path, source })
                })
                .transpose()?;
            let item = item(name, path, content, usage, &names, incular, &requirements)?;
            if let Some(missing) = item
                .requires
                .iter()
                .find(|name| !sources.contains_key(*name))
            {
                return Err(CatalogError::MissingItem {
                    item: name.clone(),
                    missing: missing.clone(),
                });
            }
            entries.push(Entry {
                previews: match item.summary.kind {
                    Kind::Component => images(package, name)?,
                    Kind::Foundation => Vec::new(),
                },
                closed: closed(package, name)?,
                examples: item
                    .examples
                    .iter()
                    .map(|example| images(package, &format!("{name}.{}", example.name)))
                    .collect::<Result<_, _>>()?,
                offers: offers(content).map_err(|source| CatalogError::Source {
                    path: path.clone(),
                    source,
                })?,
                item,
            });
        }
        if let Some(orphan) = usages.into_keys().next() {
            return Err(CatalogError::OrphanPreview(orphan));
        }
        entries.sort_by_key(|entry| {
            let name = &entry.item.summary.name;
            (name.contains('/'), name.clone())
        });
        Ok(Self { groups, entries })
    }
}

/// The group of an item, and its name in there.
#[must_use]
pub fn split_name(name: &str) -> (Option<&str>, &str) {
    name.split_once('/')
        .map_or((None, name), |(group, name)| (Some(group), name))
}

fn item(
    name: &str,
    path: &Path,
    content: &str,
    usage: Option<Usage>,
    groups: &BTreeSet<&str>,
    incular: &str,
    requirements: &BTreeMap<String, String>,
) -> Result<Item, CatalogError> {
    let (group, base) = split_name(name);
    let source = Source::parse(content, group, groups).map_err(|source| CatalogError::Source {
        path: path.to_owned(),
        source,
    })?;
    let kind = if usage.is_some() {
        Kind::Component
    } else {
        Kind::Foundation
    };
    let (main, examples) =
        usage.map_or_else(Default::default, |usage| (Some(usage.main), usage.examples));
    Ok(Item {
        schema: schema::VERSION,
        summary: Summary {
            name: name.to_owned(),
            title: title(base),
            description: source.summary,
            kind,
        },
        incular: incular.to_owned(),
        requires: source.items.into_iter().collect(),
        dependencies: dependencies(name, source.crates, requirements)?,
        files: vec![File {
            path: format!("{name}.rs"),
            sha256: sha256(content.as_bytes()),
            content: content.to_owned(),
        }],
        usage: main,
        examples,
    })
}

/// Reads a group from the documentation of its `mod.rs`: the title, then a
/// paragraph that describes it.
fn group(ui: &Path, name: &str) -> Result<Group, CatalogError> {
    let text = read(&ui.join(name).join("mod.rs"))?;
    let documentation: Vec<&str> = text
        .lines()
        .map_while(|line| line.strip_prefix("//!"))
        .map(str::trim)
        .collect();
    let mut paragraphs = documentation.split(|line| line.is_empty());
    match (paragraphs.next(), paragraphs.next()) {
        (Some(title), Some(description)) if !title.is_empty() && !description.is_empty() => {
            Ok(Group {
                name: name.to_owned(),
                title: title.join(" "),
                description: description.join(" "),
            })
        }
        _ => Err(CatalogError::Group(name.to_owned())),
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

/// The modules in `directory` other than `mod.rs`: path and source by item
/// name. Every module must compile, so `mod.rs` has to mention it.
fn modules(
    directory: &Path,
    group: Option<&str>,
) -> Result<BTreeMap<String, (PathBuf, String)>, CatalogError> {
    let declarations = read(&directory.join("mod.rs"))?;
    let declared: BTreeSet<&str> = declarations
        .split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
        .collect();
    let mut modules = BTreeMap::new();
    for path in list(directory)? {
        let name = stem(&path);
        if path.extension().is_none_or(|extension| extension != "rs") || name == "mod" {
            continue;
        }
        if !is_module_name(&name) {
            return Err(CatalogError::Name(name));
        }
        let item = group.map_or_else(|| name.clone(), |group| format!("{group}/{name}"));
        if !declared.contains(name.as_str()) {
            return Err(CatalogError::Undeclared(item));
        }
        let content = read(&path)?;
        modules.insert(item, (path, content));
    }
    Ok(modules)
}

/// The names of the directories in `directory`, sorted.
fn directories(directory: &Path) -> Result<Vec<String>, CatalogError> {
    let mut names = Vec::new();
    for path in list(directory)? {
        if path.is_dir() {
            let name = stem(&path);
            if !is_module_name(&name) {
                return Err(CatalogError::Name(name));
            }
            names.push(name);
        }
    }
    names.sort_unstable();
    Ok(names)
}

fn list(directory: &Path) -> Result<Vec<PathBuf>, CatalogError> {
    fs::read_dir(directory)
        .and_then(|entries| {
            entries
                .map(|entry| entry.map(|entry| entry.path()))
                .collect()
        })
        .map_err(|source| CatalogError::Read {
            path: directory.to_owned(),
            source,
        })
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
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

fn images(package: &Path, name: &str) -> Result<Vec<Vec<u8>>, CatalogError> {
    THEMES
        .iter()
        .map(|theme| {
            let path = package.join("previews").join(format!("{name}-{theme}.png"));
            fs::read(&path).map_err(|source| CatalogError::Read { path, source })
        })
        .collect()
}

/// The images of the main example as it starts, which only one that opens
/// something has.
fn closed(package: &Path, name: &str) -> Result<Vec<Vec<u8>>, CatalogError> {
    let name = format!("{name}.{MAIN}");
    let first = package.join("previews").join(format!("{name}-light.png"));
    if first.is_file() {
        images(package, &name)
    } else {
        Ok(Vec::new())
    }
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
