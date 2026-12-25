//! The files that `cargo incular` and the registry's pages read: an index of
//! the libraries, one of each library's icons, and the icons in pieces.

use crate::{
    icon::Icon,
    import::{ImportError, Imported, import},
    source::{Chosen, Library, License, Source},
};
use rayon::prelude::*;
use serde::Serialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs, io,
    path::{Path, PathBuf},
};
use thiserror::Error;

/// The format of the files. Clients ignore fields they do not know, so adding
/// one keeps the version; any other change needs a new one.
const SCHEMA: u32 = 1;
/// How large a piece may get before the next starts.
const PIECE: usize = 256 * 1024;
/// How different a drawing may be from its SVG, from 0 to 1.
const MOST_DIFFERENT: f32 = 0.04;

/// `v1/icons/index.json`.
#[derive(Debug, Serialize)]
pub struct Index {
    pub schema: u32,
    pub sets: Vec<Summary>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Summary {
    pub name: String,
    pub title: String,
    pub maker: String,
    pub category: String,
    /// How many icons it has.
    pub count: usize,
    /// Whether the icons have colours of their own.
    pub colorful: bool,
    pub author: Link,
    pub license: Link,
    /// What the licence asks of an app, in a sentence.
    pub conditions: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Link {
    pub name: String,
    pub url: Option<String>,
}

/// `v1/icons/<set>/index.json`.
#[derive(Debug, Serialize)]
pub struct Set {
    pub schema: u32,
    #[serde(flatten)]
    pub summary: Summary,
    /// The licence's text, when it must stay with the icons.
    pub notice: Option<String>,
    pub icons: Vec<String>,
    /// Other names of icons.
    pub aliases: BTreeMap<String, String>,
    /// The first icon in each piece, `v1/icons/<set>/<index>.json`. Icons are
    /// in the order of their names' bytes.
    pub pieces: Vec<String>,
}

/// `v1/icons/names.json`, to search every library at once.
#[derive(Debug, Serialize)]
pub struct Names {
    pub schema: u32,
    pub sets: BTreeMap<String, Vec<String>>,
}

/// `v1/icons/samples.json`: a few icons of each library, to list them with.
#[derive(Debug, Serialize)]
pub struct Samples {
    pub schema: u32,
    pub sets: BTreeMap<String, BTreeMap<String, Icon>>,
}

/// A library, ready to write.
#[derive(Debug)]
pub struct Published {
    pub set: Set,
    pub pieces: Vec<BTreeMap<String, Icon>>,
    /// Icons without anything on them, which are left out.
    pub blank: Vec<String>,
}

#[derive(Debug, Error)]
pub enum PublishError {
    #[error("{name}")]
    Import { name: String, source: ImportError },
    #[error("{name} looks different as a drawing: {difference:.3}")]
    Different { name: String, difference: f32 },
    #[error("{0:?} is not a name for an icon")]
    Name(String),
    #[error("{name} and another icon would both be the constant {constant}")]
    Constant { name: String, constant: String },
    #[error("cannot encode {}", path.display())]
    Encode {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("cannot write {}", path.display())]
    Write { path: PathBuf, source: io::Error },
}

/// Turns a library's icons into drawings.
///
/// # Errors
///
/// Names the first icon that cannot be a drawing, or is not like its SVG.
pub fn publish(
    chosen: &Chosen,
    library: &Library,
    left_out: &BTreeMap<String, String>,
    notice: Option<String>,
) -> Result<Published, PublishError> {
    let sources: Vec<Source> = library
        .icons()
        .into_iter()
        .filter(|icon| !left_out.contains_key(&format!("{}/{}", chosen.name, icon.name)))
        .collect();
    check_names(&chosen.name, &sources)?;
    let icons: Vec<Option<Icon>> = sources
        .par_iter()
        .map(|source| drawing(&format!("{}/{}", chosen.name, source.name), source))
        .collect::<Result<_, _>>()?;

    let mut names = Vec::new();
    let mut blank = Vec::new();
    let mut pieces: Vec<BTreeMap<String, Icon>> = Vec::new();
    let mut size = PIECE;
    for (source, icon) in sources.iter().zip(icons) {
        let Some(icon) = icon else {
            blank.push(source.name.to_owned());
            continue;
        };
        if !source.retired {
            names.push(source.name.to_owned());
        }
        if size >= PIECE {
            pieces.push(BTreeMap::new());
            size = 0;
        }
        size += source.body.len();
        if let Some(piece) = pieces.last_mut() {
            piece.insert(source.name.to_owned(), icon);
        }
    }
    let info = &library.info;
    let link = |name: &str, url: &str| Link {
        name: name.to_owned(),
        url: Some(url.to_owned()).filter(|url| !url.is_empty()),
    };
    let mut aliases = library.aliases();
    aliases.retain(|_, icon| pieces.iter().any(|piece| piece.contains_key(icon)));
    Ok(Published {
        set: Set {
            schema: SCHEMA,
            summary: Summary {
                name: chosen.name.clone(),
                title: info.title.clone(),
                maker: chosen.maker.clone(),
                category: chosen.category.clone(),
                count: names.len(),
                colorful: info.palette,
                author: link(&info.author.name, &info.author.url),
                license: link(&info.license.title, &info.license.url),
                conditions: conditions(&info.license),
            },
            notice,
            icons: names,
            aliases,
            pieces: pieces
                .iter()
                .filter_map(|piece| piece.keys().next().cloned())
                .collect(),
        },
        pieces,
        blank,
    })
}

/// The drawing of an icon, or none when it is blank.
fn drawing(name: &str, source: &Source) -> Result<Option<Icon>, PublishError> {
    let name = || name.to_owned();
    match import(&source.body, source.frame) {
        Ok(Imported { icon, difference }) => {
            if difference > MOST_DIFFERENT {
                return Err(PublishError::Different {
                    name: name(),
                    difference,
                });
            }
            Ok(Some(icon))
        }
        Err(ImportError::Blank) => Ok(None),
        Err(source) => Err(PublishError::Import {
            name: name(),
            source,
        }),
    }
}

/// The Rust constant `cargo incular` makes of an icon.
#[must_use]
pub fn constant(name: &str) -> String {
    let constant = name.replace('-', "_").to_uppercase();
    if constant.starts_with(|c: char| c.is_ascii_digit()) {
        format!("ICON_{constant}")
    } else {
        constant
    }
}

fn check_names(set: &str, icons: &[Source]) -> Result<(), PublishError> {
    let mut constants = BTreeSet::new();
    for name in icons.iter().map(|icon| icon.name) {
        let words = name.split('-').all(|word| {
            !word.is_empty()
                && word
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        });
        let name = || format!("{set}/{name}");
        if !words {
            return Err(PublishError::Name(name()));
        }
        let constant = constant(name().trim_start_matches(set).trim_start_matches('/'));
        if !constants.insert(constant.clone()) {
            return Err(PublishError::Constant {
                name: name(),
                constant,
            });
        }
    }
    Ok(())
}

fn conditions(license: &License) -> Option<&'static str> {
    let spdx = license.spdx.as_str();
    if spdx.contains("-NC-") {
        Some("Not for commercial use. Credit the author.")
    } else if spdx.starts_with("GPL") {
        Some("The GPL covers what includes these icons: check that it suits your app.")
    } else if spdx.starts_with("CC-BY-SA") {
        Some("Credit the author, and share changed icons under the same licence.")
    } else if spdx.starts_with("CC-BY") {
        Some("Credit the author.")
    } else if spdx.starts_with("MPL") {
        Some("Share changed icons under the same licence.")
    } else if spdx.starts_with("CC0") || spdx == "Unlicense" {
        None
    } else {
        Some("Keep the licence's notice.")
    }
}

/// Names that many libraries have, so that those can be compared.
const FAMILIAR: [&str; 8] = [
    "house", "home", "heart", "bell", "user", "search", "star", "settings",
];
/// How many icons to show of a library.
const SAMPLES: usize = 6;
/// How large a sample may be, in bytes of path data.
const SMALL: usize = 4096;

impl Published {
    /// A few icons that show what the library is like: familiar ones, and
    /// else some from all over it.
    #[must_use]
    pub fn samples(&self) -> BTreeMap<String, Icon> {
        let icons = &self.set.icons;
        let familiar = FAMILIAR.iter().filter_map(|name| {
            // Streamline and others call it `home-1` or `interface-home`.
            icons.iter().find(|icon| icon == name).or_else(|| {
                icons
                    .iter()
                    .find(|icon| icon.split('-').any(|word| word == *name))
            })
        });
        let step = (icons.len() / (SAMPLES * 4)).max(1);
        let spread = icons.iter().skip(step / 2).step_by(step);
        let mut samples = BTreeMap::new();
        for name in familiar.chain(spread).chain(icons) {
            if samples.len() == SAMPLES {
                break;
            }
            let icon = self.pieces.iter().find_map(|piece| piece.get(name));
            if let Some(icon) = icon.filter(|icon| icon.weight() <= SMALL) {
                samples.insert(name.clone(), icon.clone());
            }
        }
        samples
    }
}

/// Writes a library's files under `out`.
///
/// # Errors
///
/// Names the file that could not be written.
pub fn write(published: &Published, out: &Path) -> Result<(), PublishError> {
    let directory = out.join("v1/icons").join(&published.set.summary.name);
    write_json(&directory.join("index.json"), &published.set)?;
    for (index, piece) in published.pieces.iter().enumerate() {
        write_json(&directory.join(format!("{index}.json")), piece)?;
    }
    Ok(())
}

/// Writes the files about all `sets`.
///
/// # Errors
///
/// Names the file that could not be written.
pub fn write_index(
    sets: Vec<Set>,
    samples: BTreeMap<String, BTreeMap<String, Icon>>,
    out: &Path,
) -> Result<(), PublishError> {
    let samples = Samples {
        schema: SCHEMA,
        sets: samples,
    };
    write_json(&out.join("v1/icons/samples.json"), &samples)?;
    let index = Index {
        schema: SCHEMA,
        sets: sets.iter().map(|set| set.summary.clone()).collect(),
    };
    write_json(&out.join("v1/icons/index.json"), &index)?;
    let names = Names {
        schema: SCHEMA,
        sets: sets
            .into_iter()
            .map(|set| (set.summary.name, set.icons))
            .collect(),
    };
    write_json(&out.join("v1/icons/names.json"), &names)
}

fn write_json(path: &Path, value: &impl Serialize) -> Result<(), PublishError> {
    let text = serde_json::to_vec(value).map_err(|source| PublishError::Encode {
        path: path.to_owned(),
        source,
    })?;
    path.parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(path, text))
        .map_err(|source| PublishError::Write {
            path: path.to_owned(),
            source,
        })
}
