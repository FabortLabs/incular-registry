use crate::ui::{
    ncdai::hello::{Greeting, Hello},
    replay::Replay,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    Replay::new(|| Center::new(Hello::new(Greeting::English))).into()
}
