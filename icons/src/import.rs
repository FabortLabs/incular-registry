//! One icon from SVG to a drawing.

use crate::{
    compare,
    convert::{self, Unsupported},
    icon::Icon,
    preview,
    svg::{self, CURRENT, Frame, Pose},
};
use resvg::{
    tiny_skia::Pixmap,
    usvg::{self, Tree, roxmltree},
};
use std::fmt;
use thiserror::Error;

/// Why an icon cannot be a drawing.
#[derive(Debug, Error)]
pub enum ImportError {
    #[error("its SVG cannot be read")]
    Svg(#[from] usvg::Error),
    #[error("its SVG is not XML")]
    Xml(#[from] roxmltree::Error),
    #[error(transparent)]
    Unsupported(#[from] Unsupported),
    #[error("it cannot be written as SVG")]
    Preview(#[from] fmt::Error),
    #[error("it cannot be drawn")]
    Draw,
    #[error("nothing is on it")]
    Blank,
}

#[derive(Clone, Debug)]
pub struct Imported {
    pub icon: Icon,
    /// How different it looks, from 0 to 1.
    pub difference: f32,
}

/// Makes a drawing of the icon whose SVG has `body`, and compares them.
///
/// # Errors
///
/// Fails when the SVG is damaged, or needs what a drawing does not have.
pub fn import(body: &str, frame: Frame) -> Result<Imported, ImportError> {
    let document = svg::document(body, frame);
    let (tree, original) = if svg::is_animated(body) {
        still(&document)?
    } else {
        drawn(&document)?
    };
    if compare::ink(&original) <= 0.0 {
        return Err(ImportError::Blank);
    }
    let icon = convert::convert(&tree)?;
    let copy = svg::read(&preview::to_svg(&icon, CURRENT)?)?;
    let copy = compare::draw(&copy).ok_or(ImportError::Draw)?;
    Ok(Imported {
        difference: compare::difference(&original, &copy),
        icon,
    })
}

fn drawn(document: &str) -> Result<(Tree, Pixmap), ImportError> {
    let tree = svg::read(document)?;
    let pixels = compare::draw(&tree).ok_or(ImportError::Draw)?;
    Ok((tree, pixels))
}

/// An animated icon at rest: as its animations leave it, or else as it is
/// before them or halfway, if that shows much more.
fn still(document: &str) -> Result<(Tree, Pixmap), ImportError> {
    let mut best = drawn(&svg::posed(document, Pose::End)?)?;
    for pose in [Pose::Start, Pose::Middle] {
        let other = drawn(&svg::posed(document, pose)?)?;
        if compare::ink(&best.1) < compare::ink(&other.1) / 4.0 {
            best = other;
        }
    }
    Ok(best)
}
