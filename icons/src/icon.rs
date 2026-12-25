//! What an icon is in the registry: a drawing in terms `ui/vector.rs` has.

use serde::{Deserialize, Serialize};

/// A drawing on a grid of `width` by `height`.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Icon {
    pub width: f32,
    pub height: f32,
    /// From back to front.
    pub parts: Vec<Part>,
}

impl Icon {
    /// How long its path data is, in bytes.
    #[must_use]
    pub fn weight(&self) -> usize {
        weight(&self.parts)
    }
}

fn weight(parts: &[Part]) -> usize {
    parts
        .iter()
        .map(|part| match part {
            Part::Fill(fill) => fill.path.len(),
            Part::Stroke(stroke) => stroke.path.len(),
            Part::Layer(layer) => {
                let clip = layer.clip.as_ref().map_or(0, |clip| clip.path.len());
                let mask = layer.mask.as_ref().map_or(0, |mask| weight(&mask.parts));
                weight(&layer.parts) + clip + mask
            }
        })
        .sum()
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Part {
    Fill(Fill),
    Stroke(Stroke),
    Layer(Layer),
}

/// The inside of a path.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Fill {
    /// SVG path data.
    pub path: String,
    #[serde(default, skip_serializing_if = "is_default")]
    pub even_odd: bool,
    #[serde(default, skip_serializing_if = "is_default")]
    pub paint: Paint,
}

/// A line along a path.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Stroke {
    pub path: String,
    pub width: f32,
    #[serde(default, skip_serializing_if = "is_default")]
    pub cap: Cap,
    #[serde(default, skip_serializing_if = "is_default")]
    pub join: Join,
    #[serde(default, skip_serializing_if = "is_default")]
    pub paint: Paint,
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Cap {
    #[default]
    Butt,
    Round,
    Square,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Join {
    /// Sharp up to this many times the width.
    Miter(f32),
    Round,
    Bevel,
}

impl Default for Join {
    fn default() -> Self {
        Self::Miter(4.0)
    }
}

/// Parts that are drawn together.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Layer {
    pub parts: Vec<Part>,
    #[serde(default = "opaque", skip_serializing_if = "is_opaque")]
    pub opacity: f32,
    /// Moves the parts, and not the clip or the mask: `[a, b, c, d, e, f]` as
    /// in SVG's `matrix()`.
    #[serde(default, skip_serializing_if = "is_default")]
    pub transform: Option<[f32; 6]>,
    /// Only what is inside is drawn.
    #[serde(default, skip_serializing_if = "is_default")]
    pub clip: Option<Clip>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub mask: Option<Mask>,
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            parts: Vec::new(),
            opacity: 1.0,
            transform: None,
            clip: None,
            mask: None,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct Clip {
    pub path: String,
    #[serde(default, skip_serializing_if = "is_default")]
    pub even_odd: bool,
}

/// A drawing that shows a layer where the drawing is.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Mask {
    pub parts: Vec<Part>,
    /// Shows the layer where the drawing is light, rather than opaque.
    #[serde(default, skip_serializing_if = "is_default")]
    pub luminance: bool,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Paint {
    Tint(Tint),
    Linear(Linear),
    Radial(Radial),
}

impl Default for Paint {
    fn default() -> Self {
        Self::Tint(Tint::default())
    }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tint {
    /// The colour the app gives the icon, at this opacity.
    Current(f32),
    /// `0xRRGGBBAA`.
    Color(u32),
}

impl Default for Tint {
    fn default() -> Self {
        Self::Current(1.0)
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Linear {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub stops: Vec<(f32, Tint)>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub spread: Spread,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Radial {
    pub center: (f32, f32),
    pub radius: f32,
    /// Where the first stop is, when that is not the centre.
    #[serde(default, skip_serializing_if = "is_default")]
    pub focus: Option<(f32, f32)>,
    pub stops: Vec<(f32, Tint)>,
    #[serde(default, skip_serializing_if = "is_default")]
    pub spread: Spread,
}

/// What a gradient does before its first stop and after its last.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Spread {
    #[default]
    Pad,
    Reflect,
    Repeat,
}

fn is_default<T: Default + PartialEq>(value: &T) -> bool {
    *value == T::default()
}

const fn opaque() -> f32 {
    1.0
}

#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference"
)]
fn is_opaque(opacity: &f32) -> bool {
    *opacity >= opaque()
}
