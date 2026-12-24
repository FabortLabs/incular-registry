//! Shows every component in one window: `cargo run --bin gallery`.

use incular::prelude::*;
use incular_registry_components::{
    previews::PREVIEWS,
    ui::{switch::Switch, theme::Theme},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dark = Signal::new(false);
    // Built once, so the previews keep their state when the theme changes.
    let previews: Vec<(&str, Widget)> = PREVIEWS
        .iter()
        .map(|preview| (preview.name, (preview.build)()))
        .collect();
    let app = Application::new(move |_| {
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
        Directionality::new(
            TextDirection::Ltr,
            theme.scope(Container::new().color(theme.background).child(page)),
        )
        .into()
    })?;
    incular::run(app)?;
    Ok(())
}
