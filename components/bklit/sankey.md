# Sankey

Flows between stages, as wide as what they carry.

```sh
cargo incular add bklit/sankey
```

- Works with incular 0.1.6
- Also adds: bklit/caption, drawing, evilcharts/chart, theme

## Usage

```rust
use crate::ui::bklit::sankey::Sankey;
use incular::prelude::*;

pub fn preview() -> Widget {
    let flows = [
        ("Search", "Home", 420.0),
        ("Search", "Pricing", 180.0),
        ("Ads", "Pricing", 240.0),
        ("Ads", "Home", 90.0),
        ("Home", "Sign-up", 260.0),
        ("Home", "Left", 250.0),
        ("Pricing", "Sign-up", 310.0),
        ("Pricing", "Left", 110.0),
    ];
    Sankey::new("How people reach the sign-up", flows).into()
}
```

## ui/bklit/sankey.rs

```rust
//! Flows between stages, as wide as what they carry.

use super::{
    super::{
        drawing::{fade, filling},
        evilcharts::chart::{color, float, number},
        theme::Theme,
    },
    caption::{Captioned, Hovered},
};
use incular::{
    config::{Clip, StackFit},
    prelude::*,
};
use std::{iter::once, rc::Rc};

#[derive(Clone, Copy, Debug, PartialEq)]
struct Link {
    from: usize,
    to: usize,
    value: f32,
}

/// As large as its parent allows. In a page that scrolls it is 240 high unless
/// you say otherwise. Hover a node to see its flows.
#[derive(Clone, Debug)]
pub struct Sankey {
    label: String,
    names: Rc<[String]>,
    links: Rc<[Link]>,
    /// The column of each node, from the left.
    columns: Rc<[usize]>,
}

impl Sankey {
    /// `label` says what the chart shows, for assistive technology. Each
    /// flow goes from one name to another with a value above 0. Flows that
    /// would lead back to where they came from are left out.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        flows: impl IntoIterator<Item = (impl Into<String>, impl Into<String>, f32)>,
    ) -> Self {
        let mut names: Vec<String> = Vec::new();
        let mut links: Vec<Link> = Vec::new();
        for (from, to, value) in flows {
            if !value.is_finite() || value <= 0.0 {
                continue;
            }
            let [from, to] = [from.into(), to.into()].map(|name| {
                names
                    .iter()
                    .position(|known| *known == name)
                    .unwrap_or_else(|| {
                        names.push(name);
                        names.len() - 1
                    })
            });
            if !leads(&links, to, from) {
                links.push(Link { from, to, value });
            }
        }
        let columns = columns(names.len(), &links);
        Self {
            label: label.into(),
            names: names.into(),
            links: links.into(),
            columns: columns.into(),
        }
    }

    /// What goes through a node.
    fn through(&self, node: usize) -> f32 {
        let sum = |end: fn(&Link) -> usize| -> f32 {
            let links = self.links.iter().filter(|link| end(link) == node);
            links.map(|link| link.value).sum()
        };
        sum(|link| link.from).max(sum(|link| link.to))
    }

    fn build(&self) -> Captioned {
        let parts = self.names.iter().enumerate().map(|(node, name)| {
            let targets: Vec<String> = self
                .links
                .iter()
                .filter(|link| link.from == node)
                .map(|link| format!("{} to {}", number(link.value), self.names[link.to]))
                .collect();
            let through = number(self.through(node));
            if targets.is_empty() {
                format!("{name}: {through}")
            } else {
                format!("{name}: {through}, {}", targets.join(", "))
            }
        });
        let starts = (0..self.names.len()).filter(|node| self.columns[*node] == 0);
        let sum: f32 = starts.map(|node| self.through(node)).sum();
        let chart = self.clone();
        Captioned {
            label: self.label.clone(),
            summary: format!("Total: {}", number(sum)),
            parts: parts.collect(),
            draw: Rc::new(move |theme, hovered| chart.lay_out(theme, hovered)),
        }
    }

    /// The box of each node, and how many pixels stand for 1.
    fn places(&self, size: Size) -> (Vec<Rect>, f32) {
        const GAP: f32 = 16.0;
        let count = self.columns.iter().max().map_or(0, |last| last + 1);
        let column =
            |at: usize| (0..self.names.len()).filter(move |node| self.columns[*node] == at);
        let scale = (0..count)
            .map(|at| {
                let gaps = float(column(at).count().saturating_sub(1)) * GAP;
                let sum: f32 = column(at).map(|node| self.through(node)).sum();
                (size.height - gaps).max(1.0) / sum.max(f32::MIN_POSITIVE)
            })
            .fold(f32::INFINITY, f32::min);
        let step = (size.width - NODE) / float(count.saturating_sub(1).max(1));
        let mut places = vec![Rect::from_origin_size(Offset::ZERO, Size::ZERO); self.names.len()];
        for at in 0..count {
            let heights: f32 = column(at).map(|node| self.through(node) * scale).sum();
            let gaps = float(column(at).count().saturating_sub(1)) * GAP;
            let mut top = (size.height - heights - gaps) / 2.0;
            for node in column(at) {
                let height = self.through(node) * scale;
                places[node] = Rect::from_origin_size(
                    Offset::new(float(at) * step, top),
                    Size::new(NODE, height),
                );
                top += height + GAP;
            }
        }
        (places, scale)
    }

    fn lay_out(&self, theme: &Theme, hovered: &Hovered) -> Widget {
        let (chart, theme, hovered) = (self.clone(), *theme, hovered.clone());
        LayoutBuilder::new(move |_, constraints| {
            let size = Size::new(constraints.max_width(), constraints.max_height());
            let (places, scale) = chart.places(size);
            let last = chart.columns.iter().max().copied().unwrap_or_default();
            let nodes = places.iter().enumerate().map(|(node, place)| {
                let at_end = last > 0 && chart.columns[node] == last;
                let node = hovered.watch(node, chart.node(&theme, node, at_end));
                // Low nodes still get the height of their name.
                let height = place.size.height.max(20.0);
                let named = Positioned::new(node)
                    .top((place.size.height - height).mul_add(0.5, place.origin.y))
                    .height(height)
                    .width(LABEL);
                if at_end {
                    named.right(0.0)
                } else {
                    named.left(place.origin.x)
                }
            });
            let flows = Flows {
                links: chart.links.clone(),
                colors: (0..places.len()).map(|node| color(&theme, node)).collect(),
                places: places.clone(),
                scale,
                hovered: hovered.get(),
            };
            let layers = once(filling(flows, draw)).chain(nodes.map(Widget::from));
            Stack::new(layers)
                .fit(StackFit::Expand)
                .clip_behavior(Clip::None)
                .into()
        })
        .into()
    }

    /// The name of a node beside its bar.
    fn node(&self, theme: &Theme, node: usize, at_end: bool) -> Widget {
        let (alignment, padding) = if at_end {
            (
                Alignment::CENTER_RIGHT,
                EdgeInsets::only(0.0, 0.0, NODE + 6.0, 0.0),
            )
        } else {
            (
                Alignment::CENTER_LEFT,
                EdgeInsets::only(NODE + 6.0, 0.0, 0.0, 0.0),
            )
        };
        let name = Text::new(self.names[node].clone())
            .style(Theme::small(theme.foreground).font_weight(FontWeight::MEDIUM))
            .max_lines(Some(1))
            .overflow(TextOverflow::Ellipsis);
        Container::new()
            .alignment(alignment)
            .padding(padding)
            .child(name)
            .into()
    }
}

/// The width of the bar of a node, and of the bar with its name.
const NODE: f32 = 8.0;
const LABEL: f32 = 120.0;

/// Whether the links lead from one node to another, or both are the same.
fn leads(links: &[Link], from: usize, to: usize) -> bool {
    let mut reached = vec![from];
    let mut next = 0;
    while let Some(node) = reached.get(next).copied() {
        if node == to {
            return true;
        }
        for link in links.iter().filter(|link| link.from == node) {
            if !reached.contains(&link.to) {
                reached.push(link.to);
            }
        }
        next += 1;
    }
    false
}

/// Puts each node right of everything that flows into it.
fn columns(count: usize, links: &[Link]) -> Vec<usize> {
    let mut columns = vec![0; count];
    // Without cycles, the longest way has fewer links than there are nodes.
    for _ in 0..count {
        for link in links {
            columns[link.to] = columns[link.to].max(columns[link.from] + 1);
        }
    }
    columns
}

#[derive(PartialEq)]
struct Flows {
    links: Rc<[Link]>,
    colors: Vec<Color>,
    places: Vec<Rect>,
    scale: f32,
    hovered: Option<usize>,
}

fn draw(flows: &Flows, canvas: &mut Canvas, size: Size) {
    let mut out: Vec<f32> = flows.places.iter().map(|place| place.origin.y).collect();
    let mut into = out.clone();
    let mut links: Vec<&Link> = flows.links.iter().collect();
    // Flows leave and arrive in the order of the nodes, so fewer cross.
    links.sort_by_key(|link| (link.from, link.to));
    for link in links {
        let width = link.value * flows.scale;
        let (from, to) = (flows.places[link.from], flows.places[link.to]);
        let (start, end) = (out[link.from], into[link.to]);
        out[link.from] += width;
        into[link.to] += width;
        let (left, right) = (from.origin.x + NODE, to.origin.x);
        let bend = f32::midpoint(left, right);
        let mut path = Path::builder();
        path.move_to(Offset::new(left, start))
            .cubic_to(
                Offset::new(bend, start),
                Offset::new(bend, end),
                Offset::new(right, end),
            )
            .line_to(Offset::new(right, end + width))
            .cubic_to(
                Offset::new(bend, end + width),
                Offset::new(bend, start + width),
                Offset::new(left, start + width),
            )
            .close();
        let opacity = match flows.hovered {
            None => 0.3,
            Some(node) if node == link.from || node == link.to => 0.5,
            Some(_) => 0.1,
        };
        let paint = Paint::new().color(fade(flows.colors[link.from], opacity));
        canvas.draw_path(path.build().into(), &paint, FillRule::NonZero);
    }
    for (place, color) in flows.places.iter().zip(&flows.colors) {
        let corner = incular::painting::CornerRadii::uniform(2.0);
        let bar = Rect::from_origin_size(
            place.origin,
            Size::new(place.size.width.min(size.width), place.size.height.max(1.0)),
        );
        canvas.draw_rrect(RRect::new(bar, corner), &Paint::new().color(*color));
    }
}

impl From<Sankey> for Widget {
    fn from(value: Sankey) -> Self {
        value.build().into()
    }
}

// Adapted from Bklit UI, <https://github.com/bklit/bklit-ui>, under the MIT License:
//
// Copyright (c) 2026 uixmat
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
