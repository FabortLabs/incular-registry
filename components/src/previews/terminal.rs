use crate::ui::terminal::Terminal;
use incular::prelude::*;

pub fn preview() -> Widget {
    Terminal::new("hello")
        .command("cargo new hello")
        .output("Creating binary (application) `hello` package")
        .command("cargo run")
        .output("Compiling hello v0.1.0\nHello, world!")
        .into()
}
