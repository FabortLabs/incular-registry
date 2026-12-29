//! Melts shapes together where they come close.

use incular::{
    prelude::*,
    rendering::ColorFilter,
    widgets::{ColorFiltered, ImageFiltered},
};

/// `child` is drawn as if it were liquid. It should be nothing but filled
/// shapes: put text over it, because small details melt away.
#[must_use]
pub fn gooey(strength: f32, child: impl Into<Widget>) -> Widget {
    // The blur makes the shapes run into each other, and much more contrast
    // gives them an edge again.
    let mut matrix = [0.0; 20];
    for place in [0, 6, 12] {
        matrix[place] = 1.0;
    }
    matrix[18] = 19.0;
    matrix[19] = -9.0;
    let blurred = ImageFiltered::blur(strength, child);
    ColorFiltered::new(ColorFilter::matrix(matrix), blurred).into()
}

// Adapted from Fancy Components, <https://github.com/danielpetho/fancy>, under the MIT License:
//
// Copyright (c) 2024 Daniel Petho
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
