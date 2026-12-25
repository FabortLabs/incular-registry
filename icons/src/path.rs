//! Writing paths as short SVG path data.

use crate::number::Precision;
use resvg::tiny_skia::{Path, PathSegment, Point};

/// Writes `path` with relative commands, which are shorter. Each is relative
/// to where the text says the last one ended, so that rounding does not add
/// up.
#[must_use]
pub fn write(path: &Path, precision: Precision) -> String {
    let mut writer = Writer {
        text: String::new(),
        precision,
        last: None,
        current: (0.0, 0.0),
        start: (0.0, 0.0),
    };
    for segment in path.segments() {
        match segment {
            PathSegment::MoveTo(end) => {
                writer.command('m', &[end]);
                writer.start = writer.current;
            }
            PathSegment::LineTo(end) => writer.line(end),
            PathSegment::QuadTo(control, end) => writer.command('q', &[control, end]),
            PathSegment::CubicTo(first, second, end) => {
                writer.command('c', &[first, second, end]);
            }
            PathSegment::Close => {
                writer.text.push('z');
                writer.last = Some('z');
                writer.current = writer.start;
            }
        }
    }
    writer.text
}

struct Writer {
    text: String,
    precision: Precision,
    /// The command before, which need not be repeated.
    last: Option<char>,
    current: (f64, f64),
    start: (f64, f64),
}

impl Writer {
    fn line(&mut self, end: Point) {
        let x = self.precision.round(f64::from(end.x) - self.current.0);
        let y = self.precision.round(f64::from(end.y) - self.current.1);
        if y == 0.0 {
            self.letter('h');
            self.number(x);
            self.current.0 += x;
        } else if x == 0.0 {
            self.letter('v');
            self.number(y);
            self.current.1 += y;
        } else {
            self.command('l', &[end]);
        }
    }

    fn command(&mut self, letter: char, points: &[Point]) {
        self.letter(letter);
        let from = self.current;
        for point in points {
            let x = self.precision.round(f64::from(point.x) - from.0);
            let y = self.precision.round(f64::from(point.y) - from.1);
            self.number(x);
            self.number(y);
            self.current = (from.0 + x, from.1 + y);
        }
    }

    fn letter(&mut self, letter: char) {
        // A repeated `m` is a line.
        if self.last != Some(letter) || letter == 'm' {
            self.text.push(letter);
            self.last = Some(letter);
        }
    }

    fn number(&mut self, value: f64) {
        let number = self.precision.write(value);
        let after_number = self
            .text
            .ends_with(|last: char| last.is_ascii_digit() || last == '.');
        // `1-2` and `.5.5` are two numbers each.
        let separate = number.starts_with('-') || (number.starts_with('.') && self.has_point());
        if after_number && !separate {
            self.text.push(' ');
        }
        self.text.push_str(&number);
    }

    /// Whether the number at the end of the text has a decimal point.
    fn has_point(&self) -> bool {
        self.text
            .trim_end_matches(|c: char| c.is_ascii_digit())
            .ends_with('.')
    }
}
