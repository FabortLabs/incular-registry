use crate::ui::{
    kokonutui::{model_studio::ModelStudio, turned_model::ModelSpec},
    theme::hex,
};
use incular::prelude::*;

/// Stands in for a language model: knows a few words. None when nothing in
/// the prompt means anything to it.
fn answer(prompt: &str, spec: &ModelSpec) -> Option<ModelSpec> {
    const GLAZES: [(&str, u32); 5] = [
        ("cobalt", 0x1d_4e_d8),
        ("green", 0x6f_9f_82),
        ("red", 0xa3_26_1d),
        ("white", 0xf3_ef_e6),
        ("honey", 0xdc_9d_1d),
    ];
    let prompt = prompt.to_lowercase();
    let says = |word: &str| prompt.contains(word);
    let mut next = spec.clone();
    if let Some((_, glaze)) = GLAZES.iter().find(|(word, _)| says(word)) {
        next.glaze = hex(*glaze);
    }
    if says("rib") || (says("twist") && next.ribs == 0) {
        (next.ribs, next.rib_depth) = (18, 0.07);
    }
    if says("twist") {
        next.twist += 0.35;
    }
    if says("tall") {
        next.height = (next.height * 1.3).min(44.0);
    }
    if says("short") {
        next.height = (next.height * 0.68).max(9.0);
    }
    if says("wide") {
        for radius in &mut next.profile {
            *radius = (*radius * 1.22).min(16.0);
        }
    }
    (next != *spec).then_some(next)
}

pub fn preview() -> Widget {
    let vase = ModelSpec {
        height: 28.0,
        profile: vec![4.6, 7.4, 9.2, 8.6, 5.6, 3.3, 3.0, 4.3],
        ribs: 0,
        rib_depth: 0.0,
        twist: 0.0,
        glaze: hex(0xb9_8d_6d),
    };
    let said = Signal::new("A tall vase with a narrow neck".to_owned());
    let (spec, note) = (Signal::new(vase), Signal::new(String::new()));
    let studio = Builder::new(move |_| {
        let (say, change, tell) = (said.clone(), spec.clone(), note.clone());
        let saved = note.clone();
        let studio = ModelStudio::new(said.get(), Some(spec.get()), move |prompt| {
            let next = answer(&prompt, &change.get_untracked());
            tell.set(if next.is_some() {
                String::new()
            } else {
                "Try a shape, a colour, ribs or a twist.".to_owned()
            });
            say.set(prompt);
            if let Some(next) = next {
                change.set(next);
            }
        })
        .suggestions(["Cobalt glaze", "Add ribs", "Twist it", "Shorter and wider"])
        // Your app writes the file.
        .on_export(move |file| {
            saved.set(format!("Made a file of {} kB.", file.len() / 1000));
        });
        let note = note.get();
        if note.is_empty() {
            studio.into()
        } else {
            studio.note(note).into()
        }
    });
    SizedBox::new().width(420.0).child(studio).into()
}
