use crate::ui::ncdai::fluid_gradient_text::FluidGradientText;
use incular::prelude::*;

/// Move the pointer from side to side.
pub fn preview() -> Widget {
    FluidGradientText::new("incular").into()
}
