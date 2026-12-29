use crate::ui::{
    evilcharts::{
        composed_chart::{ComposedChart, Dots, Drawn, Emphasis, Stacking, Stroking},
        curve::Curve,
        texture::{Backdrop, Texture},
    },
    theme::hex,
};
use incular::prelude::*;

const MONTHS: [&str; 8] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];
const DESKTOP: [f32; 8] = [186.0, 305.0, 237.0, 173.0, 209.0, 264.0, 318.0, 290.0];
const MOBILE: [f32; 8] = [80.0, 200.0, 120.0, 190.0, 130.0, 140.0, 172.0, 155.0];

pub fn preview() -> Widget {
    let series = [
        Drawn::bars("Visitors", DESKTOP).texture(Texture::Fading),
        Drawn::line("Orders", MOBILE).dots(Dots::Rings),
    ];
    chart(series).curve(Curve::Monotone).into()
}

/// Glowing
pub fn glowing() -> Widget {
    let series = [
        Drawn::bars("Visitors", DESKTOP).texture(Texture::Capped),
        Drawn::line("Orders", MOBILE).glows(),
    ];
    chart(series).curve(Curve::Smooth).into()
}

/// Marching dashes
///
/// The dashes run along the line, for what is live.
pub fn marching() -> Widget {
    let series = [
        Drawn::area("Visitors", DESKTOP).stroking(Stroking::Marching),
        Drawn::area("Orders", MOBILE).stroking(Stroking::Marching),
    ];
    chart(series).curve(Curve::Monotone).into()
}

/// Ping
///
/// A wave on the last value.
pub fn ping() -> Widget {
    let line = Drawn::line("Visitors", DESKTOP).dots(Dots::Ping);
    chart([line])
        .curve(Curve::Monotone)
        .backdrop(Backdrop::Dots)
        .into()
}

/// Two colours
pub fn two_colors() -> Widget {
    let line = Drawn::area("Visitors", DESKTOP)
        .colors(hex(0x6a_4c_e2), hex(0xf4_72_30))
        .glows();
    chart([line]).curve(Curve::Smooth).into()
}

/// Hatched
pub fn hatched() -> Widget {
    textured(Texture::Hatched)
}

/// Two tones
pub fn duotone() -> Widget {
    textured(Texture::Duotone)
}

/// Capped
pub fn capped() -> Widget {
    textured(Texture::Capped)
}

/// Blocks
pub fn blocks() -> Widget {
    textured(Texture::Blocks)
}

/// Dotted area
pub fn dotted_area() -> Widget {
    let area = Drawn::area("Visitors", DESKTOP).texture(Texture::Dotted);
    chart([area]).curve(Curve::Monotone).into()
}

/// Lined area
pub fn lined_area() -> Widget {
    let area = Drawn::area("Visitors", DESKTOP).texture(Texture::Lines);
    chart([area]).curve(Curve::Step).into()
}

/// Hatched area
pub fn hatched_area() -> Widget {
    let area = Drawn::area("Visitors", DESKTOP).texture(Texture::Hatched);
    chart([area]).into()
}

/// Shares
///
/// How much of each month every series has.
pub fn shares() -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP),
        Drawn::bars("Mobile", MOBILE).texture(Texture::Hatched),
    ];
    chart(series).stacking(Stacking::Shares).into()
}

/// Shares as areas
pub fn share_areas() -> Widget {
    let series = [
        Drawn::area("Desktop", DESKTOP).texture(Texture::Solid),
        Drawn::area("Mobile", MOBILE).texture(Texture::Solid),
    ];
    chart(series)
        .stacking(Stacking::Shares)
        .curve(Curve::Monotone)
        .into()
}

/// Best month
///
/// Only the highest one has its full colour, until you point at another.
pub fn best_month() -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP),
        Drawn::bars("Mobile", MOBILE),
    ];
    chart(series)
        .stacking(Stacking::Stacked)
        .emphasis(Emphasis::Highest)
        .into()
}

/// Reveal
///
/// What is right of the pointer fades.
pub fn reveal() -> Widget {
    let series = [
        Drawn::area("Desktop", DESKTOP),
        Drawn::area("Mobile", MOBILE),
    ];
    chart(series)
        .curve(Curve::Monotone)
        .emphasis(Emphasis::UpToHovered)
        .into()
}

/// Crosses behind
pub fn crosses_behind() -> Widget {
    backed(Backdrop::Crosses)
}

/// Plusses behind
pub fn plusses_behind() -> Widget {
    backed(Backdrop::Plusses)
}

/// Squares behind
pub fn squares_behind() -> Widget {
    backed(Backdrop::Squares)
}

fn chart(series: impl IntoIterator<Item = Drawn>) -> ComposedChart {
    ComposedChart::new("Visitors per month", MONTHS, series)
}

fn textured(texture: Texture) -> Widget {
    let series = [
        Drawn::bars("Desktop", DESKTOP).texture(texture),
        Drawn::bars("Mobile", MOBILE).texture(texture),
    ];
    chart(series).into()
}

fn backed(backdrop: Backdrop) -> Widget {
    let line = Drawn::line("Visitors", DESKTOP).dots(Dots::Filled);
    chart([line])
        .curve(Curve::Monotone)
        .backdrop(backdrop)
        .into()
}
