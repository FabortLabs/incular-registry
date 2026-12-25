//! The design tokens in `ui/theme.rs`, for the page that edits them.

use serde::Serialize;

/// The themes as `theme.json` has them.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Themes {
    /// The colours' names, in the order of the source.
    pub tokens: Vec<String>,
    /// Their values, such as `18181b`.
    pub light: Vec<String>,
    pub dark: Vec<String>,
}

impl Themes {
    /// Reads the functions `light` and `dark`, if the source has them.
    #[must_use]
    pub fn read(source: &str) -> Option<Self> {
        let light = colors(source, "light")?;
        let dark = colors(source, "dark")?;
        let names = |colors: &[(String, String)]| -> Vec<String> {
            colors.iter().map(|(name, _)| name.clone()).collect()
        };
        let values = |colors: Vec<(String, String)>| -> Vec<String> {
            colors.into_iter().map(|(_, value)| value).collect()
        };
        let tokens = names(&light);
        (!tokens.is_empty() && tokens == names(&dark)).then(|| Self {
            tokens,
            light: values(light),
            dark: values(dark),
        })
    }
}

/// The lines like `primary: hex(0x18_18_1b),` of a function.
fn colors(source: &str, function: &str) -> Option<Vec<(String, String)>> {
    let (_, body) = source.split_once(&format!("fn {function}() -> Self"))?;
    let (body, _) = body.split_once("\n    }\n")?;
    Some(
        body.lines()
            .filter_map(|line| {
                let (name, value) = line.trim().split_once(": hex(0x")?;
                let value = value.strip_suffix("),")?;
                Some((name.to_owned(), value.replace('_', "")))
            })
            .collect(),
    )
}
