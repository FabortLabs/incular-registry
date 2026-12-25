//! Renders every preview offscreen, and holds each to the accessibility
//! guidelines a machine can check.
//!
//! `UPDATE_PREVIEWS=1` writes the images the registry's site shows, and
//! `UPDATE_PREVIEWS=kibo/` only those whose name starts with `kibo/`.

use crate::support::{Harness, center};
use incular::{
    core::Transform, painting::LayerTree, prelude::*, runtime::Screenshot, semantics::Role,
};
use incular_registry_components::{
    previews::{Example, Opening, previews},
    ui::{now::TimeZone, theme::Theme},
};
use incular_wgpu::WgpuRenderer;
use std::{
    collections::HashMap,
    fs::{self, File},
    path::{Path, PathBuf},
    sync::{
        LazyLock, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

const THEMES: [(&str, Theme); 2] = [("light", Theme::light()), ("dark", Theme::dark())];

/// The one renderer of all tests: Mesa's software driver can crash when several
/// devices draw at once. Hold it only while it draws.
pub fn renderer() -> MutexGuard<'static, WgpuRenderer> {
    /// It keeps what it drew until a window shows its next frame, and there is
    /// no window, so a new one takes its place after this many uses.
    const USES: usize = 200;
    static USED: AtomicUsize = AtomicUsize::new(0);
    static RENDERER: LazyLock<Mutex<WgpuRenderer>> = LazyLock::new(|| Mutex::new(headless()));
    // A failed assertion of another test says nothing about the renderer.
    let mut renderer = RENDERER.lock().unwrap_or_else(PoisonError::into_inner);
    if USED.fetch_add(1, Ordering::Relaxed) % USES == USES - 1 {
        *renderer = headless();
    }
    renderer
}

fn headless() -> WgpuRenderer {
    let renderer = pollster::block_on(WgpuRenderer::new_headless());
    renderer.expect("a GPU or software renderer")
}

/// Every example with its name: `button` for the main one of a component and
/// `button.sizes` for another.
pub fn examples() -> impl Iterator<Item = (String, &'static Example)> {
    previews().flat_map(|preview| {
        preview
            .examples
            .iter()
            .enumerate()
            .map(|(index, example)| match index {
                0 => (preview.name.to_owned(), example),
                _ => (format!("{}.{}", preview.name, example.name), example),
            })
    })
}

/// How wide the image of an example is, and the space around what it shows.
const fn frame(example: &Example) -> [u16; 2] {
    if example.wide { [960, 0] } else { [480, 24] }
}

/// Whether nothing drawn in `app`, which was captured, is larger than its
/// place.
fn fits(app: &mut Harness) -> bool {
    let overflows = app.runtime.tree_mut().take_flex_overflow_diagnostics();
    overflows.is_empty()
}

const MIN_HEIGHT: u16 = 140;
/// Higher than any example.
const ROOM: u16 = 1200;

/// The height for an image of the example: how far down it draws when it is at
/// the top of a high window, unless it says.
fn image_height(example: &Example) -> u16 {
    if let Some(height) = example.height {
        return height;
    }
    let [width, margin] = frame(example);
    let theme = Theme::light();
    let mut app = window(example, theme, ROOM, true);
    let image = capture(&mut app, &mut renderer(), 1.0);
    assert!(fits(&mut app), "{} is too large for a place", example.name);
    let page = [
        theme.background.red,
        theme.background.green,
        theme.background.blue,
    ];
    let (pixels, _) = image.pixels().as_chunks::<4>();
    let last = pixels
        .iter()
        .rposition(|pixel| pixel[..3] != page)
        .and_then(|last| u16::try_from(last / usize::from(width) + 1).ok())
        .expect("it draws something");
    assert!(
        last < ROOM - margin.max(1),
        "{} fills its window: give it a height",
        example.name
    );
    // What ends with something that is not seen needs more than that.
    let mut height = (last + margin).max(MIN_HEIGHT);
    let overflows = |height| {
        let mut app = window(example, theme, height, true);
        let _ = capture(&mut app, &mut renderer(), 1.0);
        !fits(&mut app)
    };
    while overflows(height) {
        height += 2;
    }
    height
}

/// Nine minutes past ten on 12 June 2026, an hour ahead of UTC: in an image,
/// no time passes.
const MORNING: i64 = 1_781_255_376;

/// The example in a window, opened if it starts closed.
fn window(example: &Example, theme: Theme, height: u16, at_top: bool) -> Harness {
    let content = (example.build)();
    let [width, margin] = frame(example);
    // What opens needs the room under it.
    let alignment = if at_top {
        Alignment::TOP_CENTER
    } else {
        Alignment::CENTER
    };
    let framed = Container::new()
        .alignment(alignment)
        .padding(EdgeInsets::all(f32::from(margin)))
        .child(content);
    let framed = TimeZone::new(3600).stopped_at(MORNING).scope(framed);
    let mut app = Harness::sized(theme, [width, height], framed);
    match example.opening {
        None => {}
        Some(Opening::Press(label)) => app.click(Role::Button, label),
        Some(Opening::Hover(label)) => {
            let pointed = app
                .nodes()
                .find(|node| node.label.as_deref() == Some(label));
            let bounds = pointed.expect("nothing to point at").bounds;
            app.hover_at(center(bounds));
        }
        Some(Opening::Type(label)) => {
            app.click(Role::TextField, label);
            app.text("a");
        }
        Some(Opening::RightClick(label)) => {
            let center = center(app.node(Role::Group, label).bounds);
            app.right_click_at(center);
        }
    }
    // Past every opening animation; what loops goes on.
    app.advance(Duration::from_secs(2));
    app.settle();
    app
}

pub fn capture(app: &mut Harness, renderer: &mut WgpuRenderer, scale: f64) -> Screenshot {
    // As the window shows it: the framework's own image of a view leaves what
    // is open under what comes after it.
    let painted = app.runtime.tree_mut().paint();
    let bounds = Rect::from_origin_size(Offset::ZERO, app.size);
    let mut layers = LayerTree::new();
    let picture = layers.create_picture(painted, bounds);
    let whole = layers.create_transform(Transform::IDENTITY);
    layers.set_children(whole, vec![picture]);
    let scene = layers
        .record_offset_layer_for_image(whole, bounds, scale)
        .expect("the view was painted");
    let frame = renderer
        .capture_layer_image(&scene)
        .expect("the frame renders");
    Screenshot::from_rgba8(frame.width, frame.height, frame.rgba8).expect("a valid frame")
}

fn write_png(path: &Path, image: &Screenshot) {
    let file = File::create(path).expect("the image file opens");
    let mut encoder = png::Encoder::new(file, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(image.pixels()))
        .expect("the image is written");
}

#[test]
fn every_preview_draws_something_in_both_themes() {
    let update = std::env::var("UPDATE_PREVIEWS").ok();
    let prefix = update.as_deref().filter(|update| *update != "1");
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("previews");
    // Large images only to be written: they take four times the memory.
    let scale = if update.is_some() { 2.0 } else { 1.0 };
    let mut problems = Vec::new();
    for (label, example) in examples() {
        if prefix.is_some_and(|prefix| !label.starts_with(prefix)) {
            continue;
        }
        let mut images = vec![(label.clone(), *example)];
        if example.opening.is_some() {
            // As it starts, for where it can then be opened.
            let closed = Example {
                opening: None,
                ..*example
            };
            images.push((format!("{label}.{}", example.name), closed));
        }
        for (label, example) in images {
            let height = image_height(&example);
            for (name, theme) in THEMES {
                let mut app = window(&example, theme, height, example.below);
                let image = capture(&mut app, &mut renderer(), scale);
                if !fits(&mut app) {
                    problems.push(format!("{label} is too large for its window"));
                }
                let background = theme.background;
                let page = [background.red, background.green, background.blue];
                let (pixels, _) = image.pixels().as_chunks::<4>();
                let drawn = pixels.iter().filter(|pixel| pixel[..3] != page).count();
                if drawn <= 50 {
                    problems.push(format!("{label} in the {name} theme drew {drawn} pixels"));
                }
                let path = directory.join(format!("{label}-{name}.png"));
                if update.is_some() {
                    let group = path.parent().expect("a directory of images");
                    fs::create_dir_all(group).expect("a directory for the group");
                    write_png(&path, &image);
                } else if !path.is_file() {
                    problems.push(format!("run with UPDATE_PREVIEWS=1: {path:?}"));
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

#[test]
fn every_preview_meets_the_accessibility_guidelines() {
    let rule = |entries: &[(&str, &str)]| -> HashMap<String, String> {
        entries
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    };
    // Contrast is checked on the theme's colors below: the guideline that
    // samples pixels mistakes the edge of a small badge for its text.
    let rules = [
        rule(&[("type", "labeledTapTarget")]),
        // WCAG 2.2 target size, level AA.
        rule(&[("type", "minimumTapTarget"), ("targetSize", "24")]),
    ];
    let mut problems = Vec::new();
    for (label, example) in examples() {
        for (name, theme) in THEMES {
            let height = example.height.unwrap_or(ROOM);
            let mut app = window(example, theme, height, example.below);
            for rule in &rules {
                let result = incular::testing::flutter_accessibility_evaluations(
                    &mut app.runtime,
                    &mut renderer(),
                    rule,
                )
                .expect("the guideline runs");
                problems.extend(
                    result
                        .result
                        .iter()
                        .map(|finding| format!("{label} ({name}): {}", finding.message)),
                );
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

fn luminance(color: Color) -> f64 {
    let channel = |value: u8| {
        let value = f64::from(value) / 255.0;
        if value <= 0.040_45 {
            value / 12.92
        } else {
            ((value + 0.055) / 1.055).powf(2.4)
        }
    };
    0.0722f64.mul_add(
        channel(color.blue),
        0.2126f64.mul_add(channel(color.red), 0.7152 * channel(color.green)),
    )
}

fn contrast(a: Color, b: Color) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[test]
fn theme_colors_have_enough_contrast() {
    for (name, theme) in THEMES {
        let text = [
            ("foreground", theme.foreground, theme.background),
            ("card", theme.card_foreground, theme.card),
            ("popover", theme.popover_foreground, theme.popover),
            ("primary", theme.primary_foreground, theme.primary),
            ("secondary", theme.secondary_foreground, theme.secondary),
            ("accent", theme.accent_foreground, theme.accent),
            (
                "destructive",
                theme.destructive_foreground,
                theme.destructive,
            ),
            ("muted", theme.muted_foreground, theme.muted),
            ("muted on page", theme.muted_foreground, theme.background),
            ("muted on card", theme.muted_foreground, theme.card),
            ("destructive text", theme.destructive_text(), theme.accent),
        ];
        for (pair, content, surface) in text {
            let ratio = contrast(content, surface);
            assert!(ratio >= 4.5, "{name} {pair}: {ratio:.2}");
        }
        // WCAG 1.4.11: outlines that identify a control.
        for (pair, line, surface) in [
            ("input", theme.input, theme.background),
            ("ring", theme.ring, theme.background),
            ("ring on card", theme.ring, theme.card),
        ] {
            let ratio = contrast(line, surface);
            assert!(ratio >= 3.0, "{name} {pair}: {ratio:.2}");
        }
    }
}

#[test]
fn every_preview_can_be_in_a_page_that_scrolls() {
    let failed: Vec<String> = examples()
        .filter(|(_, example)| {
            std::panic::catch_unwind(|| {
                let example = Center::new((example.build)()).height_factor(1.0);
                let page = SingleChildScrollView::new(SizedBox::new().width(400.0).child(example));
                Harness::sized(Theme::light(), [480, 400], page);
            })
            .is_err()
        })
        .map(|(label, _)| label)
        .collect();
    assert!(failed.is_empty(), "{}", failed.join(" "));
}
