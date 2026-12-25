//! Drawings back as SVG, to compare them with what they were made from.

use crate::icon::{
    Cap, Clip, Fill, Icon, Join, Layer, Linear, Mask, Paint, Part, Radial, Spread, Stroke, Tint,
};
use std::fmt::{self, Write};

/// The document that shows `icon`, in `current` where it has no colour of its
/// own.
///
/// # Errors
///
/// None: writing to a string does not fail.
pub fn to_svg(icon: &Icon, current: (u8, u8, u8)) -> Result<String, fmt::Error> {
    let mut writer = Writer {
        text: String::new(),
        current,
        names: 0,
    };
    let Icon {
        width,
        height,
        parts,
    } = icon;
    write!(
        writer.text,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {width} {height}\" \
         width=\"{width}\" height=\"{height}\">"
    )?;
    writer.parts(parts)?;
    writer.text.push_str("</svg>");
    Ok(writer.text)
}

struct Writer {
    text: String,
    current: (u8, u8, u8),
    /// How many definitions have been named.
    names: usize,
}

impl Writer {
    fn parts(&mut self, parts: &[Part]) -> fmt::Result {
        parts.iter().try_for_each(|part| match part {
            Part::Fill(Fill {
                path,
                even_odd,
                paint,
            }) => {
                let paint = self.paint("fill", paint)?;
                let rule = if *even_odd { "evenodd" } else { "nonzero" };
                write!(
                    self.text,
                    "<path d=\"{path}\" {paint} fill-rule=\"{rule}\"/>"
                )
            }
            Part::Stroke(Stroke {
                path,
                width,
                cap,
                join,
                paint,
            }) => {
                let paint = self.paint("stroke", paint)?;
                let cap = match cap {
                    Cap::Butt => "butt",
                    Cap::Round => "round",
                    Cap::Square => "square",
                };
                let (join, limit) = match join {
                    Join::Miter(limit) => ("miter", *limit),
                    Join::Round => ("round", 4.0),
                    Join::Bevel => ("bevel", 4.0),
                };
                write!(
                    self.text,
                    "<path d=\"{path}\" fill=\"none\" {paint} stroke-width=\"{width}\" \
                     stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" \
                     stroke-miterlimit=\"{limit}\"/>"
                )
            }
            Part::Layer(layer) => self.layer(layer),
        })
    }

    fn layer(&mut self, layer: &Layer) -> fmt::Result {
        let mut attributes = format!("opacity=\"{}\"", layer.opacity);
        if let Some(Clip { path, even_odd }) = &layer.clip {
            let name = self.name();
            let rule = if *even_odd { "evenodd" } else { "nonzero" };
            write!(
                self.text,
                "<clipPath id=\"{name}\"><path d=\"{path}\" clip-rule=\"{rule}\"/></clipPath>"
            )?;
            write!(attributes, " clip-path=\"url(#{name})\"")?;
        }
        if let Some(Mask { parts, luminance }) = &layer.mask {
            let name = self.name();
            let kind = if *luminance { "luminance" } else { "alpha" };
            write!(
                self.text,
                "<mask id=\"{name}\" maskUnits=\"userSpaceOnUse\" x=\"-9999\" y=\"-9999\" \
                 width=\"19998\" height=\"19998\" style=\"mask-type:{kind}\">"
            )?;
            self.parts(parts)?;
            self.text.push_str("</mask>");
            write!(attributes, " mask=\"url(#{name})\"")?;
        }
        write!(self.text, "<g {attributes}>")?;
        if let Some([a, b, c, d, e, f]) = layer.transform {
            write!(
                self.text,
                "<g transform=\"matrix({a} {b} {c} {d} {e} {f})\">"
            )?;
            self.parts(&layer.parts)?;
            self.text.push_str("</g>");
        } else {
            self.parts(&layer.parts)?;
        }
        self.text.push_str("</g>");
        Ok(())
    }

    fn name(&mut self) -> String {
        self.names += 1;
        format!("d{}", self.names)
    }

    /// The attributes that paint a `fill` or a `stroke`.
    fn paint(&mut self, what: &str, paint: &Paint) -> Result<String, fmt::Error> {
        let name = match paint {
            Paint::Tint(tint) => {
                let (color, opacity) = self.tint(*tint);
                return Ok(format!("{what}=\"{color}\" {what}-opacity=\"{opacity}\""));
            }
            Paint::Linear(Linear {
                from,
                to,
                stops,
                spread,
            }) => {
                let name = self.name();
                write!(
                    self.text,
                    "<linearGradient id=\"{name}\" gradientUnits=\"userSpaceOnUse\" x1=\"{}\" \
                     y1=\"{}\" x2=\"{}\" y2=\"{}\" spreadMethod=\"{}\">",
                    from.0,
                    from.1,
                    to.0,
                    to.1,
                    method(*spread)
                )?;
                self.stops(stops)?;
                self.text.push_str("</linearGradient>");
                name
            }
            Paint::Radial(Radial {
                center,
                radius,
                focus,
                stops,
                spread,
            }) => {
                let name = self.name();
                let focus = focus.unwrap_or(*center);
                write!(
                    self.text,
                    "<radialGradient id=\"{name}\" gradientUnits=\"userSpaceOnUse\" cx=\"{}\" \
                     cy=\"{}\" r=\"{radius}\" fx=\"{}\" fy=\"{}\" spreadMethod=\"{}\">",
                    center.0,
                    center.1,
                    focus.0,
                    focus.1,
                    method(*spread)
                )?;
                self.stops(stops)?;
                self.text.push_str("</radialGradient>");
                name
            }
        };
        Ok(format!("{what}=\"url(#{name})\""))
    }

    fn stops(&mut self, stops: &[(f32, Tint)]) -> fmt::Result {
        stops.iter().try_for_each(|(offset, tint)| {
            let (color, opacity) = self.tint(*tint);
            write!(
                self.text,
                "<stop offset=\"{offset}\" stop-color=\"{color}\" stop-opacity=\"{opacity}\"/>"
            )
        })
    }

    fn tint(&self, tint: Tint) -> (String, f32) {
        match tint {
            Tint::Current(opacity) => {
                let (red, green, blue) = self.current;
                (format!("#{red:02x}{green:02x}{blue:02x}"), opacity)
            }
            Tint::Color(color) => {
                let [red, green, blue, alpha] = color.to_be_bytes();
                (
                    format!("#{red:02x}{green:02x}{blue:02x}"),
                    f32::from(alpha) / 255.0,
                )
            }
        }
    }
}

const fn method(spread: Spread) -> &'static str {
    match spread {
        Spread::Pad => "pad",
        Spread::Reflect => "reflect",
        Spread::Repeat => "repeat",
    }
}
