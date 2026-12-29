use crate::ui::ncdai::hello::{Greeting, Hello};
use incular::prelude::*;

pub fn preview() -> Widget {
    Hello::new(Greeting::English).speed(1.7).into()
}

/// Spanish
pub fn spanish() -> Widget {
    Hello::new(Greeting::Spanish).speed(2.0).into()
}

/// Vietnamese
pub fn vietnamese() -> Widget {
    Hello::new(Greeting::Vietnamese)
        .speed(3.6)
        .height(70.0)
        .into()
}

/// Hindi
pub fn hindi() -> Widget {
    Hello::new(Greeting::Hindi).speed(2.6).height(110.0).into()
}
