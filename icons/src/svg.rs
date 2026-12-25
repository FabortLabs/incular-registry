//! Icons as SVG documents.

use resvg::usvg::{
    Options, Resolvers, Tree,
    roxmltree::{self, Document, Node},
};
use std::{collections::BTreeMap, fmt::Write as _};

/// A colour no icon uses, which stands for the colour an app gives an icon.
pub const CURRENT: (u8, u8, u8) = (0x0b, 0x1e, 0x2d);

const NAMESPACES: &str =
    r#"xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink""#;

/// The part of the plane an icon shows.
#[derive(Clone, Copy, Debug)]
pub struct Frame {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

/// The document of an icon: `body` is what is between its `<svg>` tags.
#[must_use]
pub fn document(body: &str, frame: Frame) -> String {
    let Frame {
        left,
        top,
        width,
        height,
    } = frame;
    let (red, green, blue) = CURRENT;
    format!(
        "<svg {NAMESPACES} viewBox=\"{left} {top} {width} {height}\" width=\"{width}\" \
         height=\"{height}\" color=\"#{red:02x}{green:02x}{blue:02x}\">{body}</svg>"
    )
}

/// Reads a document with everything resolved: styles, references, units.
///
/// # Errors
///
/// Fails when it is not an SVG document.
pub fn read(document: &str) -> Result<Tree, resvg::usvg::Error> {
    Tree::from_str(document, &Options::default(), &Resolvers::default())
}

#[must_use]
pub fn is_animated(body: &str) -> bool {
    body.contains("<animate") || body.contains("<set")
}

/// A moment of an animated icon.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Pose {
    /// Before anything moves.
    Start,
    /// With every animation half done.
    Middle,
    /// When the animations have ended. Those that repeat, or that end where
    /// they began, only show what they were hiding.
    End,
}

/// An animated document at one moment.
///
/// # Errors
///
/// Fails when it is not XML.
pub fn posed(document: &str, pose: Pose) -> Result<String, roxmltree::Error> {
    let document = Document::parse(document)?;
    let mut text = String::new();
    write_node(document.root_element(), pose, &mut text);
    Ok(text)
}

fn is_animation(node: &Node) -> bool {
    node.tag_name().name().starts_with("animate") || node.tag_name().name() == "set"
}

/// The attribute an animation has changed at a moment, and its value.
fn changed<'a>(animation: &Node<'a, '_>, pose: Pose) -> Option<(&'a str, String)> {
    let values: Vec<&str> = match animation.attribute("values") {
        Some(values) => values
            .split(';')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .collect(),
        None => vec![animation.attribute("to")?],
    };
    let value = match pose {
        Pose::Start => return None,
        Pose::Middle => halfway(&values)?,
        Pose::End => {
            let stays = animation.attribute("fill") == Some("freeze")
                && animation.attribute("repeatCount") != Some("indefinite");
            // Rain that is hidden before it falls.
            let hidden = animation.attribute("attributeName") == Some("opacity")
                && animation
                    .parent()
                    .is_some_and(|parent| parent.attribute("opacity") == Some("0"));
            if stays {
                (*values.last()?).to_owned()
            } else if hidden {
                halfway(&values)?
            } else {
                return None;
            }
        }
    };
    match animation.tag_name().name() {
        "animateTransform" => {
            let kind = animation.attribute("type").unwrap_or("translate");
            Some(("transform", format!("{kind}({value})")))
        }
        _ => Some((animation.attribute("attributeName")?, value)),
    }
}

/// The value in the middle, or between the two there.
fn halfway(values: &[&str]) -> Option<String> {
    let (before, after) = (
        values.get(values.len().checked_sub(1)? / 2)?,
        values.get(values.len() / 2)?,
    );
    let numbers = |value: &str| -> Option<Vec<f32>> {
        value
            .split([' ', ','])
            .filter(|number| !number.is_empty())
            .map(|number| number.parse().ok())
            .collect()
    };
    match (numbers(before), numbers(after)) {
        (Some(before), Some(after)) if before.len() == after.len() => {
            let between: Vec<String> = before
                .into_iter()
                .zip(after)
                .map(|(before, after)| before.midpoint(after).to_string())
                .collect();
            Some(between.join(" "))
        }
        _ => Some((*before).to_owned()),
    }
}

fn write_node(node: Node, pose: Pose, text: &mut String) {
    let name = node.tag_name().name();
    let mut attributes: BTreeMap<String, String> = node
        .attributes()
        .map(|attribute| {
            let name = match attribute.namespace() {
                Some("http://www.w3.org/1999/xlink") => format!("xlink:{}", attribute.name()),
                _ => attribute.name().to_owned(),
            };
            (name, attribute.value().to_owned())
        })
        .collect();
    for animation in node.children().filter(is_animation) {
        if let Some((name, value)) = changed(&animation, pose) {
            attributes.insert(name.to_owned(), value);
        }
    }
    text.push('<');
    text.push_str(name);
    if node.parent().is_none_or(|parent| parent.is_root()) {
        text.push(' ');
        text.push_str(NAMESPACES);
    }
    for (name, value) in attributes {
        let value = value
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('"', "&quot;");
        // Writing to a string cannot fail.
        let _ = write!(text, " {name}=\"{value}\"");
    }
    text.push('>');
    for child in node.children().filter(|child| !is_animation(child)) {
        if child.is_element() {
            write_node(child, pose, text);
        } else if let Some(content) = child.text().filter(|_| child.is_text()) {
            // The rules of a `<style>`.
            text.push_str(&content.replace('&', "&amp;").replace('<', "&lt;"));
        }
    }
    let _ = write!(text, "</{name}>");
}
