//! The components' examples in a web page: `start` shows one, and `set_theme`
//! changes its colours. `server/src/assets/live.html` is that page.

#![cfg(target_arch = "wasm32")]

use incular::{prelude::*, runtime::UiDispatcher, text::register_application_font_as};
use incular_registry_components::{
    previews::{Example, previews},
    ui::{clipboard::Clipboard, now::TimeZone, theme::Theme},
};
use std::cell::OnceCell;
use wasm_bindgen::prelude::*;

/// The width that the images of the examples leave them.
const EXAMPLE_WIDTH: f32 = 432.0;

thread_local! {
    static DISPATCHER: OnceCell<UiDispatcher> = const { OnceCell::new() };
    static THEME: OnceCell<Signal<Theme>> = const { OnceCell::new() };
}

/// Shows the examples in `names`, which spaces separate.
///
/// `button` is the main one of a component and `button.sizes` another. `theme`
/// is like the one that [`set_theme`] takes, and `offset` is how many seconds
/// the clocks here are ahead of UTC. One that is `embedded` in a page is as
/// wide as in its image.
///
/// # Errors
///
/// Fails when there are no such examples, or the browser cannot draw it.
#[wasm_bindgen]
pub fn start(names: &str, theme: &str, offset: i32, embedded: bool) -> Result<(), JsError> {
    let shown: Vec<&Example> = names.split_whitespace().filter_map(find).collect();
    let opens = shown.iter().any(|example| example.below);
    // Some are whole windows, on their own.
    let fills = matches!(shown.as_slice(), [example] if example.wide);
    let mut examples: Vec<Widget> = shown.iter().map(|example| (example.build)()).collect();
    let content = match examples.len() {
        0 => return Err(JsError::new("there is no such example")),
        1 if embedded && !fills => {
            let width = Constraints::new(0.0, EXAMPLE_WIDTH, 0.0, f32::INFINITY);
            ConstrainedBox::new(width, examples.remove(0)).into()
        }
        1 => examples.remove(0),
        _ => sheet(examples),
    };
    let theme = THEME.with(|shared| shared.get_or_init(|| Signal::new(parse(theme))).clone());
    // What opens needs the room under it.
    let alignment = if opens {
        Alignment::TOP_CENTER
    } else {
        Alignment::CENTER
    };
    let app = Application::new(move |context| {
        context.dispatch(|runtime| {
            DISPATCHER.with(|shared| {
                shared.get_or_init(|| {
                    register_mono();
                    runtime.dispatcher()
                });
            });
        });
        let framed = Container::new()
            .alignment(alignment)
            .padding(EdgeInsets::all(if fills { 0.0 } else { 24.0 }))
            .child(content.clone());
        let page = TimeZone::new(offset).scope(theme.get().scope(framed));
        Directionality::new(TextDirection::Ltr, Clipboard::scope(context, page)).into()
    })
    .map_err(|error| JsError::new(&error.to_string()))?;
    incular::run(app).map_err(|error| JsError::new(&error.to_string()))
}

/// Gives `Theme::mono` its font. The first font that is registered is the one
/// for all other text, so this must come after the app has its own.
fn register_mono() {
    register_application_font_as("Mono", include_bytes!("../fonts/JetBrainsMono-Regular.ttf"));
    register_application_font_as("Mono", include_bytes!("../fonts/JetBrainsMono-Bold.ttf"));
}

fn find(name: &str) -> Option<&'static Example> {
    let (component, example) = name.split_once('.').unwrap_or((name, "preview"));
    let preview = previews().find(|preview| preview.name == component)?;
    let mut examples = preview.examples.iter();
    examples.find(|candidate| candidate.name == example)
}

/// Changes the theme: `dark` or `light`, then what is different from it, like
/// `dark primary=ff8800 radius=4`.
#[wasm_bindgen]
pub fn set_theme(theme: &str) {
    let theme = parse(theme);
    DISPATCHER.with(|dispatcher| {
        if let Some(dispatcher) = dispatcher.get() {
            // In a turn of the app, which then draws a frame.
            dispatcher.dispatch(move |_| {
                THEME.with(|shared| {
                    if let Some(shared) = shared.get() {
                        shared.set(theme);
                    }
                });
            });
        }
    });
}

/// Several examples at once, in as many columns as fit.
fn sheet(examples: Vec<Widget>) -> Widget {
    let cells = examples
        .into_iter()
        .map(|example| {
            SizedBox::new()
                .width(400.0)
                .child(Center::new(example).height_factor(1.0))
                .into()
        })
        .collect::<Vec<Widget>>();
    SingleChildScrollView::new(
        Center::new(
            Wrap::new(cells)
                .alignment(WrapAlignment::Center)
                .spacing(24.0)
                .run_spacing(32.0),
        )
        .height_factor(1.0),
    )
    .into()
}

fn parse(text: &str) -> Theme {
    let mut words = text.split_whitespace();
    let mut theme = if words.next() == Some("dark") {
        Theme::dark()
    } else {
        Theme::light()
    };
    for (name, value) in words.filter_map(|word| word.split_once('=')) {
        if name == "radius" {
            if let Ok(radius) = value.parse() {
                theme.radius = radius;
            }
        } else if let (Some(token), Ok(color)) =
            (token(&mut theme, name), u32::from_str_radix(value, 16))
        {
            let [_, red, green, blue] = color.to_be_bytes();
            *token = Color::rgba(red, green, blue, 255);
        }
    }
    theme
}

fn token<'a>(theme: &'a mut Theme, name: &str) -> Option<&'a mut Color> {
    Some(match name {
        "background" => &mut theme.background,
        "foreground" => &mut theme.foreground,
        "card" => &mut theme.card,
        "card_foreground" => &mut theme.card_foreground,
        "popover" => &mut theme.popover,
        "popover_foreground" => &mut theme.popover_foreground,
        "primary" => &mut theme.primary,
        "primary_foreground" => &mut theme.primary_foreground,
        "secondary" => &mut theme.secondary,
        "secondary_foreground" => &mut theme.secondary_foreground,
        "muted" => &mut theme.muted,
        "muted_foreground" => &mut theme.muted_foreground,
        "accent" => &mut theme.accent,
        "accent_foreground" => &mut theme.accent_foreground,
        "destructive" => &mut theme.destructive,
        "destructive_foreground" => &mut theme.destructive_foreground,
        "border" => &mut theme.border,
        "input" => &mut theme.input,
        "ring" => &mut theme.ring,
        _ => return None,
    })
}
