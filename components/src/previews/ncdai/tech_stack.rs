use crate::ui::ncdai::tech_stack::{TechStack, Tool};
use incular::prelude::*;

pub fn preview() -> Widget {
    // Your links go here.
    let tools = |names: &[&str]| -> Vec<_> {
        let names = names.iter().copied();
        names.map(|name| Tool::new(name).link(|| {})).collect()
    };
    TechStack::new([
        ("Languages", tools(&["Rust", "TypeScript", "Python"])),
        (
            "Interface",
            tools(&["Incular", "React", "Tailwind CSS", "Radix UI"]),
        ),
        ("Data", tools(&["PostgreSQL", "SQLite", "Redis"])),
        ("Tools", tools(&["Git", "Figma", "Docker"])),
    ])
    .into()
}
