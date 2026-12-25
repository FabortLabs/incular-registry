//! Numbers as short as they can be while the drawing stays the same.

use std::fmt::Write as _;

/// How finely an icon's numbers are written.
#[derive(Clone, Copy, Debug)]
pub struct Precision {
    decimals: usize,
}

impl Precision {
    /// A part in at least ten thousand of a drawing with these sides.
    #[must_use]
    pub fn of(width: f32, height: f32) -> Self {
        let decimals = match width.max(height) {
            size if size <= 6.4 => 4,
            size if size <= 64.0 => 3,
            size if size <= 640.0 => 2,
            size if size <= 6400.0 => 1,
            _ => 0,
        };
        Self { decimals }
    }

    #[must_use]
    pub fn finer(self) -> Self {
        Self {
            decimals: self.decimals + 2,
        }
    }

    #[must_use]
    pub fn round(self, value: f64) -> f64 {
        let scale = self.scale();
        let rounded = (value * scale).round() / scale;
        // Not -0.
        if rounded == 0.0 { 0.0 } else { rounded }
    }

    fn scale(self) -> f64 {
        (0..self.decimals).fold(1.0, |scale, _| scale * 10.0)
    }

    /// `value`, rounded and without needless zeros: `.5`, `-1`.
    #[must_use]
    pub fn write(self, value: f64) -> String {
        let mut text = String::new();
        // Writing to a string cannot fail.
        let _ = write!(text, "{:.*}", self.decimals, self.round(value));
        if text.contains('.') {
            text.truncate(text.trim_end_matches('0').trim_end_matches('.').len());
        }
        if let Some(fraction) = text.strip_prefix("0.") {
            return format!(".{fraction}");
        }
        if let Some(fraction) = text.strip_prefix("-0.") {
            return format!("-.{fraction}");
        }
        text
    }
}
