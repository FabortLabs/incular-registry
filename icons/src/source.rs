//! Reading the icon libraries: which ones, from a package of Iconify JSON.

use crate::svg::Frame;
use flate2::read::GzDecoder;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fmt::Write as _,
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
};
use tar::Archive;
use thiserror::Error;

/// `sets.toml`: what to import.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sources {
    pub package: Package,
    /// Icons that cannot be drawings, with the reason.
    #[serde(default)]
    pub left_out: BTreeMap<String, String>,
    pub sets: Vec<Chosen>,
}

/// The package that has every library.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Package {
    pub version: String,
    pub url: String,
    pub sha256: String,
}

/// A library to import.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chosen {
    pub name: String,
    /// Who the library is listed under.
    pub maker: String,
    pub category: String,
}

/// A library as the package has it.
#[derive(Debug, Deserialize)]
pub struct Library {
    pub info: Info,
    icons: BTreeMap<String, Drawn>,
    #[serde(default)]
    aliases: BTreeMap<String, Alias>,
    #[serde(flatten)]
    frame: PartialFrame,
}

#[derive(Debug, Deserialize)]
pub struct Info {
    #[serde(rename = "name")]
    pub title: String,
    pub author: Author,
    pub license: License,
    /// Whether the icons have colours of their own.
    #[serde(default)]
    pub palette: bool,
}

#[derive(Debug, Deserialize)]
pub struct Author {
    pub name: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Deserialize)]
pub struct License {
    pub title: String,
    pub spdx: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Debug, Deserialize)]
struct Drawn {
    body: String,
    /// No longer in the library, but still in apps that use it.
    #[serde(default)]
    hidden: bool,
    #[serde(flatten)]
    frame: PartialFrame,
}

/// An icon that is another one, perhaps the other way round.
#[derive(Debug, Deserialize)]
struct Alias {
    parent: String,
    #[serde(default, rename = "hFlip")]
    mirrored: bool,
    #[serde(default, rename = "vFlip")]
    upturned: bool,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
struct PartialFrame {
    left: Option<f32>,
    top: Option<f32>,
    width: Option<f32>,
    height: Option<f32>,
}

/// One icon's SVG.
#[derive(Clone, Debug)]
pub struct Source<'a> {
    pub name: &'a str,
    pub body: String,
    pub frame: Frame,
    /// Whether the library no longer has it.
    pub retired: bool,
}

#[derive(Debug, Error)]
pub enum SourceError {
    #[error("cannot read {}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("cannot understand {}", path.display())]
    Sources {
        path: PathBuf,
        source: Box<toml::de::Error>,
    },
    #[error("{} has the digest {found} instead of {expected}", path.display())]
    Digest {
        path: PathBuf,
        found: String,
        expected: String,
    },
    #[error("cannot unpack the icons")]
    Unpack(#[source] io::Error),
    #[error("cannot understand the library {name:?}")]
    Library {
        name: String,
        source: serde_json::Error,
    },
    #[error("the package has no library {0:?}")]
    Missing(String),
}

impl Sources {
    /// # Errors
    ///
    /// Fails when the file cannot be read or is not what it should be.
    pub fn load(path: &Path) -> Result<Self, SourceError> {
        let text = fs::read_to_string(path).map_err(|source| SourceError::Read {
            path: path.to_owned(),
            source,
        })?;
        toml::from_str(&text).map_err(|source| SourceError::Sources {
            path: path.to_owned(),
            source: Box::new(source),
        })
    }
}

/// Reads the libraries called `names` from the package at `path`.
///
/// # Errors
///
/// Fails when the package is not the one expected, or lacks a library.
pub fn libraries(
    path: &Path,
    package: &Package,
    names: &[&str],
) -> Result<BTreeMap<String, Library>, SourceError> {
    let bytes = fs::read(path).map_err(|source| SourceError::Read {
        path: path.to_owned(),
        source,
    })?;
    let found = hex(&Sha256::digest(&bytes));
    if found != package.sha256 {
        return Err(SourceError::Digest {
            path: path.to_owned(),
            found,
            expected: package.sha256.clone(),
        });
    }
    let mut libraries = BTreeMap::new();
    let mut archive = Archive::new(GzDecoder::new(bytes.as_slice()));
    for entry in archive.entries().map_err(SourceError::Unpack)? {
        let mut entry = entry.map_err(SourceError::Unpack)?;
        let path = entry.path().map_err(SourceError::Unpack)?.into_owned();
        let Some(name) = path
            .strip_prefix("package/json")
            .ok()
            .filter(|_| path.extension().is_some_and(|kind| kind == "json"))
            .and_then(Path::file_stem)
            .and_then(|name| names.iter().find(|wanted| name == **wanted))
        else {
            continue;
        };
        let mut text = String::new();
        entry
            .read_to_string(&mut text)
            .map_err(SourceError::Unpack)?;
        libraries.insert((*name).to_owned(), Library::parse(name, &text)?);
    }
    if let Some(missing) = names.iter().find(|name| !libraries.contains_key(**name)) {
        return Err(SourceError::Missing((*missing).to_owned()));
    }
    Ok(libraries)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        // Writing to a string cannot fail.
        let _ = write!(text, "{byte:02x}");
        text
    })
}

impl Library {
    /// # Errors
    ///
    /// Fails when `text` is not a library in Iconify's format.
    pub fn parse(name: &str, text: &str) -> Result<Self, SourceError> {
        serde_json::from_str(text).map_err(|source| SourceError::Library {
            name: name.to_owned(),
            source,
        })
    }

    /// Every icon that is not merely another name for one, by name.
    #[must_use]
    pub fn icons(&self) -> Vec<Source<'_>> {
        let drawn = self.icons.iter().map(|(name, icon)| Source {
            name,
            body: icon.body.clone(),
            frame: self.frame(icon),
            retired: icon.hidden,
        });
        let turned = self.aliases.iter().filter_map(|(name, alias)| {
            let icon = self.icons.get(&alias.parent)?;
            let frame = self.frame(icon);
            let transform = alias.transform(frame)?;
            Some(Source {
                name,
                body: format!("<g transform=\"{transform}\">{}</g>", icon.body),
                frame,
                retired: icon.hidden,
            })
        });
        let mut icons: Vec<Source> = drawn.chain(turned).collect();
        icons.sort_by_key(|icon| icon.name);
        icons
    }

    /// Other names, and the icons they are for.
    #[must_use]
    pub fn aliases(&self) -> BTreeMap<String, String> {
        self.aliases
            .iter()
            .filter(|(name, alias)| {
                !alias.mirrored
                    && !alias.upturned
                    && self.icons.contains_key(&alias.parent)
                    && !self.icons.contains_key(*name)
            })
            .map(|(name, alias)| (name.clone(), alias.parent.clone()))
            .collect()
    }

    fn frame(&self, icon: &Drawn) -> Frame {
        /// What Iconify's format has where a library says nothing.
        const SIDE: f32 = 16.0;
        let (own, shared) = (icon.frame, self.frame);
        Frame {
            left: own.left.or(shared.left).unwrap_or_default(),
            top: own.top.or(shared.top).unwrap_or_default(),
            width: own.width.or(shared.width).unwrap_or(SIDE),
            height: own.height.or(shared.height).unwrap_or(SIDE),
        }
    }
}

impl Alias {
    /// What turns the other icon into this one, if anything does.
    fn transform(&self, frame: Frame) -> Option<String> {
        if !self.mirrored && !self.upturned {
            return None;
        }
        let (x, dx) = if self.mirrored {
            (-1, 2.0f32.mul_add(frame.left, frame.width))
        } else {
            (1, 0.0)
        };
        let (y, dy) = if self.upturned {
            (-1, 2.0f32.mul_add(frame.top, frame.height))
        } else {
            (1, 0.0)
        };
        Some(format!("matrix({x} 0 0 {y} {dx} {dy})"))
    }
}
