//! A greeting that writes itself by hand.

use super::super::{
    drawing::{drawing, fade, stroke},
    letters::{run, spoken},
    path_data::path,
    theme::Theme,
};
use incular::{prelude::*, rendering::PathMetric};
use std::{rc::Rc, sync::Arc, time::Duration};

/// What it says.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Greeting {
    /// hello
    #[default]
    English,
    /// hola
    Spanish,
    /// xin chào
    Vietnamese,
    /// नमस्ते
    Hindi,
}

/// One movement of the pen: when it starts, how long it takes, both in
/// seconds, and its way as SVG path data.
#[derive(Clone, Copy)]
struct Stroke(f32, f32, &'static str);

impl Greeting {
    const fn text(self) -> &'static str {
        match self {
            Self::English => "hello",
            Self::Spanish => "hola",
            Self::Vietnamese => "xin chào",
            Self::Hindi => "नमस्ते",
        }
    }

    /// The room that the strokes are in.
    fn size(self) -> Size {
        match self {
            Self::English => Size::new(638.0, 200.0),
            Self::Spanish => Size::new(562.0, 200.0),
            Self::Vietnamese => Size::new(1009.0, 200.0),
            Self::Hindi => Size::new(605.0, 273.0),
        }
    }

    const fn strokes(self) -> &'static [Stroke] {
        match self {
            Self::English => &ENGLISH,
            Self::Spanish => &SPANISH,
            Self::Vietnamese => &VIETNAMESE,
            Self::Hindi => &HINDI,
        }
    }
}

/// It writes itself once when it appears. For people who want less motion it
/// is there at once.
#[derive(Clone, Copy, Debug)]
pub struct Hello {
    greeting: Greeting,
    height: f32,
    speed: f32,
}

/// The strokes as they are on screen.
struct Ink {
    parts: Vec<(Stroke, PathMetric)>,
    seconds: f32,
}

impl Hello {
    #[must_use]
    pub const fn new(greeting: Greeting) -> Self {
        Self {
            greeting,
            height: 80.0,
            speed: 1.0,
        }
    }

    /// Defaults to 80.
    #[must_use]
    pub const fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    /// 2 writes twice as fast.
    #[must_use]
    pub const fn speed(mut self, speed: f32) -> Self {
        self.speed = speed;
        self
    }

    fn ink(self) -> Ink {
        let strokes = self.greeting.strokes().iter();
        let parts: Vec<_> = strokes
            .filter_map(|&Stroke(start, long, data)| {
                let way = path(data).compute_metrics(false).next()?;
                Some((Stroke(start, long, data), way))
            })
            .collect();
        let ends = parts.iter().map(|(stroke, _)| stroke.0 + stroke.1);
        Ink {
            seconds: ends.fold(0.0, f32::max),
            parts,
        }
    }

    fn build(self, ink: &Rc<Ink>, color: Color) -> Widget {
        let room = self.greeting.size();
        let scale = self.height / room.height;
        let size = Size::new(room.width * scale, self.height);
        let ink = Rc::clone(ink);
        let long = Duration::from_secs_f32(ink.seconds / self.speed.max(0.1));
        let written = run(1.0, long, move |phase| {
            let ink = Rc::clone(&ink);
            let written = Written {
                ink,
                room: room.height,
                phase,
                color,
            };
            drawing(size, written, draw)
        });
        spoken(self.greeting.text(), written)
    }
}

struct Written {
    ink: Rc<Ink>,
    /// How high the room of the strokes is.
    room: f32,
    /// How much of the time has gone.
    phase: f32,
    color: Color,
}

impl PartialEq for Written {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.ink, &other.ink)
            && self.phase.total_cmp(&other.phase).is_eq()
            && self.color == other.color
    }
}

fn draw(written: &Written, canvas: &mut Canvas, size: Size) {
    /// How wide the ink is in the room of the strokes.
    const PEN: f32 = 14.9;
    canvas.save();
    canvas.scale(size.height / written.room);
    let now = written.phase * written.ink.seconds;
    for (Stroke(start, long, _), way) in &written.ink.parts {
        let part = ((now - start) / long).clamp(0.0, 1.0);
        if part <= 0.0 {
            continue;
        }
        // The pen starts and ends slowly, and its ink comes at once.
        let along = Curve::EaseInOut.transform(part) * way.length();
        let color = fade(written.color, (part * 2.0).min(1.0));
        let drawn = Arc::new(way.extract_path(0.0, along, true));
        canvas.draw_path(drawn, &stroke(color, PEN), FillRule::NonZero);
    }
    canvas.restore();
}

impl From<Hello> for Widget {
    fn from(value: Hello) -> Self {
        Self::with_mounted_value(
            move || Rc::new(value.ink()),
            move |ink, context| value.build(ink, Theme::of(context).foreground),
        )
    }
}

const ENGLISH: [Stroke; 2] = [
    Stroke(
        0.0,
        0.8,
        "M8.69 166.55C36.23 151.23 61.34 131.54 89.81 98.02C109.20 75.14 119.62 49.02 120.12 31.00C120.37 17.60 113.83 7.43 101.75 7.43C88.35 7.43 79.92 17.60 74.71 40.93C69.00 66.57 64.78 96.00 54.11 190.35",
    ),
    Stroke(
        0.7,
        2.8,
        "M55.16 181.13C60.62 133.11 81.41 98.04 107.96 98.04C123.84 98.04 133.93 110.70 131.07 128.81C129.45 139.48 127.58 150.40 125.40 163.06C122.86 178.94 130.12 191.34 152.12 191.34C184.19 191.34 219.18 173.52 237.09 145.91C243.19 136.50 245.68 128.07 245.92 119.88C246.17 104.99 237.73 93.82 222.85 93.82C203.99 93.82 189.6 115.17 189.6 142.46C189.6 171.74 205.48 192.34 239.20 192.34C285.06 192.34 335.86 137.29 359.19 75.85C365.78 58.51 368.26 42.40 368.26 31.15C368.26 17.80 364.04 7.55 352.13 7.55C340.46 7.55 332.77 16.61 325.82 30.91C317.68 47.49 311.66 71.41 309.20 98.45C303 166.30 316.89 191.34 349.93 191.34C390 191.34 434.54 135.53 457.28 75.66C463.80 58.51 466.27 42.40 466.27 31.15C466.27 17.80 462.05 7.55 450.14 7.55C438.48 7.55 430.79 16.61 423.84 30.91C415.70 47.49 409.68 71.41 407.21 98.45C401.01 166.30 414.91 191.34 444.41 191.34C473.87 191.34 489.87 165.67 499.47 138.40C508.95 111.44 520.61 94.82 544.93 94.82C565.03 94.82 580.91 109.71 580.91 137.75C580.91 168.76 560.79 192.09 535.36 192.34C512.98 192.58 498.28 174.47 499.77 147.17C501.51 116.90 519.87 94.82 543.94 94.82C557.83 94.82 569.51 100.99 578.68 107.72C603.54 125.86 622.70 114.65 630.04 96.71",
    ),
];

const SPANISH: [Stroke; 5] = [
    Stroke(
        0.0,
        0.8,
        "M8.69 169.42c27.49-16.18 51.28-36.49 77.82-72.42 18.62-25.21 27.73-47.89 28.23-65.96.248-13.39-6.20-23.56-18.36-23.56-13.4 0-21.83 10.16-27.04 33.49-5.70 25.64-9.92 55.06-20.59 149.42",
    ),
    Stroke(
        0.7,
        0.8,
        "M49.79 181.16c5.26-46.27 26.25-83.08 52.80-83.08 15.88 0 25.97 12.65 23.10 30.76-1.61 10.67-4.52 23.07-6.19 35.23-2.02 15.38 3.76 27.29 21.65 27.29 25.25 0 41.15-24.52 48.03-53.56",
    ),
    Stroke(
        1.4,
        1.6,
        "M234.60 94.36c-24.82 2.00-43.39 23.04-46.89 51.86-3.22 26.30 11.41 46.15 34.73 46.15 28.28 0 46.65-24.31 47.89-54.59.992-29.03-12.90-43.67-31.76-43.67-14.88 0-22.82 11.16-22.33 24.81.484 18.66 14.47 39.61 43.83 42.28 40.72 3.71 96.42-26.39 118.91-85.59 6.48-17.07 8.95-33.18 8.95-44.43 0-13.34-4.21-23.59-16.12-23.59-11.66 0-19.35 9.05-26.30 23.35-8.14 16.58-14.16 40.50-16.62 67.54-6.20 67.84 7.69 92.89 37.42 92.89 30.12 0 50.04-26.11 58.66-56.31",
    ),
    Stroke(
        2.9,
        0.7,
        "M503.23 112.86c-4.86-11.19-15.20-18.75-31.66-18.75-27.29 0-47.80 27.29-49.15 56.57-1.17 26.79 11.19 41.86 28.80 41.68 25.00-.25 43.37-24.80 51.58-76.76 1.01-6.41 2.06-13.10 3.07-19.51",
    ),
    Stroke(
        3.5,
        0.8,
        "m505.87 96.09-3.07 19.50c-4.48 28.44-6.54 39.66-6.32 46.99.518 17.12 6.67 28.78 22.06 28.78 19.35 0 30.21-13.15 35.42-27.54",
    ),
];

const VIETNAMESE: [Stroke; 10] = [
    Stroke(
        0.0,
        0.3,
        "M102.23 96.22C75.68 127.24 45.16 158.75 11.41 190.52",
    ),
    Stroke(
        0.4,
        0.7,
        "M7.69 116.57C9.67 105.16 16.87 95.73 28.53 95.73C40.44 95.73 46.89 105.40 53.34 124.01C56.74 133.28 60.13 142.54 63.52 151.81C73.68 179.58 81.19 191.51 100.85 191.51C128.72 191.51 154.04 159.14 161.59 118.50C162.92 111.32 164.77 103.73 166.04 96.22",
    ),
    Stroke(
        1.0,
        0.5,
        "M166.04 96.22C163.19 113.10 160.56 126.99 158.92 139.40C157.98 147.59 157.54 154.54 157.59 161.48C157.72 179.35 164.76 191.51 182.69 191.51C209.39 191.51 236.18 159.12 243.73 118.5C245.06 111.32 247.01 103.75 248.13 96.22",
    ),
    Stroke(
        1.5,
        0.3,
        "M248.13 96.22C243.42 127.74 239.45 158.75 234.49 190.27",
    ),
    Stroke(
        1.8,
        0.9,
        "M237.87 167.95C244.70 121.32 265.50 94.24 290.32 94.24C307.69 94.24 316.62 106.15 315.13 123.02C313.89 135.68 309.67 150.32 308.68 162.72C307.44 179.85 316.49 191.51 330.76 191.51C348.72 191.51 359.30 179.31 364.14 165.96",
    ),
    Stroke(
        2.6,
        1.1,
        "M535.91 109.87C531.26 100.44 520.94 93.49 505.45 93.49C476.51 93.49 462.04 117.81 462.04 143.37C462.04 171.50 482.26 192.50 511.30 192.50C559.76 192.50 592.90 136.70 621.58 97.88C640.76 71.91 649.87 49.23 650.37 31.16C650.62 17.76 644.16 7.60 632.01 7.60C618.61 7.60 610.17 17.76 604.96 41.10C599.25 66.74 595.03 96.16 584.36 190.52",
    ),
    Stroke(
        3.6,
        1.0,
        "M585.41 181.29C590.67 135.02 611.66 98.21 638.21 98.21C654.09 98.21 664.18 110.86 661.32 128.98C659.70 139.65 656.79 152.05 655.12 164.21C653.10 179.60 658.89 191.51 676.81 191.51C702.17 191.51 717.37 164.07 725.61 135.19",
    ),
    Stroke(
        4.6,
        0.8,
        "M803.87 112.99C799.00 101.8 788.66 94.24 772.20 94.24C744.91 94.24 724.39 121.53 723.05 150.81C721.87 177.61 734.24 192.68 751.85 192.50C776.85 192.25 795.23 167.69 803.43 115.74C804.44 109.33 805.49 102.63 806.51 96.22",
    ),
    Stroke(
        5.4,
        1.5,
        "M806.51 96.22C805.48 102.73 804.46 109.23 803.43 115.73C798.95 144.17 796.88 155.39 797.10 162.72C797.62 179.85 803.78 191.51 820.06 191.51C842.56 191.51 860.96 164.72 870.26 138.28C879.65 111.61 891.31 94.98 915.63 94.98C935.73 94.98 951.61 109.87 951.61 137.91C951.61 168.93 931.48 192.25 906.05 192.50C883.68 192.75 868.98 174.63 870.47 147.34C872.20 117.07 890.57 94.98 914.64 94.98C928.53 94.98 940.20 101.16 949.38 107.89C974.24 126.03 993.40 114.82 1000.74 96.88",
    ),
    Stroke(
        7.0,
        0.8,
        "M763.02 19.30C768.73 34.68 780.39 48.33 792.05 55.53",
    ),
];

const HINDI: [Stroke; 10] = [
    Stroke(
        0.0,
        0.6,
        "M42.38 150.00C53.29 153.47 60.49 162.29 60.49 175.56C60.49 189.95 50.32 201.11 36.67 201.11C24.02 201.11 14.84 192.18 14.84 179.03C14.84 160.26 31.21 148.26 56.52 149.01C82.08 149.75 103.72 163.66 120.36 185.06",
    ),
    Stroke(
        0.6,
        0.4,
        "M133.50 93.58C124.45 153.87 117.30 209.68 111.71 264.98",
    ),
    Stroke(
        1.0,
        0.6,
        "M216.55 90.91C217.11 117.97 216.81 137.68 214.86 160.06C212.00 193.05 200.11 213.11 180.93 213.11C169.29 213.11 160.84 205.33 160.84 193.39C160.84 177.22 175.90 164.28 203.65 165.37C229.86 166.41 256.65 174.86 275.13 192.02",
    ),
    Stroke(
        1.6,
        0.4,
        "M289.48 90.00C280.25 150.16 272.67 207.78 267.37 263.00",
    ),
    Stroke(
        2.0,
        0.6,
        "M373.94 90.01C394.81 102.05 408.09 128.60 408.09 154.07C408.09 185.14 387.46 205.58 358.47 205.58C330.24 205.58 311.14 186.03 317.52 170.35C322.86 157.23 341.37 156.81 356.23 168.86C374.67 183.81 382.04 216.76 385.02 261.16",
    ),
    Stroke(
        2.6,
        0.4,
        "M403.47 177.54C418.08 183.32 439.16 184.31 458.42 179.80",
    ),
    Stroke(
        3.0,
        0.4,
        "M556.98 88.13C546.80 149.61 538.37 207.01 531.91 262.90",
    ),
    Stroke(
        3.4,
        0.6,
        "M536.89 222.46C541.98 183.33 528.68 152.48 496.43 152.48C472.36 152.48 453.75 175.06 453.75 203.10C453.75 223.45 461.19 245.78 475.09 261.41",
    ),
    Stroke(
        4.0,
        0.6,
        "M521.25 45.43C485.61 43.01 474.85 32.39 474.85 21.52C474.85 12.83 482.71 7.04 493.50 7.46C518.28 8.37 542.96 35.33 555.57 70.44",
    ),
    Stroke(
        4.6,
        0.8,
        "M7.44 88.67C30.91 88.87 59.00 89.20 95.37 89.20C132.17 89.20 208.16 89.25 253.62 89.20C295.09 89.15 396.68 89.02 452.78 89.02C506.18 89.02 552.84 88.44 596.93 87.28",
    ),
];

// Adapted from Chanhdai, <https://github.com/ncdai/chanhdai.com>, under the MIT License:
//
// Copyright (c) 2026 Chánh Đại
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
