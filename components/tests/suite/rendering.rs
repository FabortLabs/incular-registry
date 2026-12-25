//! Renders every preview offscreen, and holds each to the accessibility
//! guidelines a machine can check.
//!
//! `UPDATE_PREVIEWS=1` writes the images the registry's site shows, and
//! `UPDATE_PREVIEWS=kibo/` only those whose name starts with `kibo/`.

use crate::support::{Harness, center};
use incular::{prelude::*, runtime::Screenshot, semantics::Role};
use incular_registry_components::{
    previews::{Opening, Preview, previews},
    ui::theme::Theme,
};
use incular_wgpu::WgpuRenderer;
use std::{
    collections::HashMap,
    fs::{self, File},
    path::{Path, PathBuf},
    time::Duration,
};

const THEMES: [(&str, Theme); 2] = [("light", Theme::light()), ("dark", Theme::dark())];

pub fn renderer() -> WgpuRenderer {
    pollster::block_on(WgpuRenderer::new_headless()).expect("a GPU or software renderer")
}

/// The preview, opened if it starts closed.
fn show(preview: &Preview, theme: Theme) -> Harness {
    let content = (preview.build)();
    // What opens needs the room under it.
    let alignment = if preview.opening.is_some() {
        Alignment::TOP_CENTER
    } else {
        Alignment::CENTER
    };
    let framed = Container::new()
        .alignment(alignment)
        .padding(EdgeInsets::all(24.0))
        .child(content);
    let mut app = Harness::sized(theme, [480, preview.height], framed);
    match preview.opening {
        None => {}
        Some(Opening::Press(label)) => app.click(Role::Button, label),
        Some(Opening::Hover(label)) => {
            let role = if app.find(Role::Link, label).is_some() {
                Role::Link
            } else {
                Role::Button
            };
            let center = center(app.node(role, label).bounds);
            app.hover_at(center);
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
    let scene = app
        .runtime
        .tree_mut()
        .record_painted_view_for_image(scale)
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
    let mut renderer = renderer();
    let update = std::env::var("UPDATE_PREVIEWS").ok();
    let prefix = update.as_deref().filter(|update| *update != "1");
    let directory = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("previews");
    let chosen = |preview: &&Preview| prefix.is_none_or(|prefix| preview.name.starts_with(prefix));
    for preview in previews().filter(chosen) {
        for (name, theme) in THEMES {
            let mut app = show(preview, theme);
            let image = capture(&mut app, &mut renderer, 2.0);
            let background = theme.background;
            let drawn = image
                .pixels()
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|pixel| pixel[..3] != [background.red, background.green, background.blue])
                .count();
            assert!(
                drawn > 200,
                "{} in the {name} theme drew {drawn} pixels",
                preview.name
            );
            let path = directory.join(format!("{}-{name}.png", preview.name));
            if update.is_some() {
                let group = path.parent().expect("a directory of images");
                fs::create_dir_all(group).expect("a directory for the group");
                write_png(&path, &image);
            } else {
                assert!(path.is_file(), "run with UPDATE_PREVIEWS=1: {path:?}");
            }
        }
    }
}

#[test]
fn every_preview_meets_the_accessibility_guidelines() {
    let mut renderer = renderer();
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
    for preview in previews() {
        for (name, theme) in THEMES {
            let mut app = show(preview, theme);
            for rule in &rules {
                let result = incular::testing::flutter_accessibility_evaluations(
                    &mut app.runtime,
                    &mut renderer,
                    rule,
                )
                .expect("the guideline runs");
                problems.extend(
                    result
                        .result
                        .iter()
                        .map(|finding| format!("{} ({name}): {}", preview.name, finding.message)),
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
    let failed: Vec<&str> = previews()
        .filter(|preview| {
            std::panic::catch_unwind(|| {
                let page = SingleChildScrollView::new((preview.build)());
                Harness::sized(Theme::light(), [480, 400], page);
            })
            .is_err()
        })
        .map(|preview| preview.name)
        .collect();
    assert!(failed.is_empty(), "{}", failed.join(" "));
}
