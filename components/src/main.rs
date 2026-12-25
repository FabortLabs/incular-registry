//! Shows every component in one window: `cargo run --bin gallery`.

use incular::prelude::*;
use incular_registry_components::{
    previews::previews,
    ui::{clipboard::Clipboard, switch::Switch, theme::Theme},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dark = Signal::new(false);
    // Built once, so the previews keep their state when the theme changes.
    let previews: Vec<(String, Widget)> = previews()
        .flat_map(|preview| {
            preview
                .examples
                .iter()
                .map(|example| (preview.name, example))
        })
        .map(|(name, example)| (format!("{name}: {}", example.name), (example.build)()))
        .collect();
    let app = Application::new(move |context| {
        let theme = if dark.get() {
            Theme::dark()
        } else {
            Theme::light()
        };
        let title = |text: &str| Text::new(text).style(Theme::label(theme.muted_foreground));
        let toggle = Row::new([
            Widget::from(title("Dark theme")),
            Switch::new("Dark theme", dark.clone()).into(),
        ])
        .spacing(12.0);
        let mut sections: Vec<Widget> = vec![toggle.into()];
        sections.extend(previews.iter().map(|(name, preview)| {
            Column::new([Widget::from(title(name)), preview.clone()])
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(12.0)
                .into()
        }));
        let page = SingleChildScrollView::new(
            Column::new(sections)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Start)
                .spacing(32.0),
        )
        .padding(EdgeInsets::all(32.0));
        let page = Clipboard::scope(context, theme.scope(page));
        Directionality::new(TextDirection::Ltr, page).into()
    })?;
    incular::run(app)?;
    Ok(())
}
