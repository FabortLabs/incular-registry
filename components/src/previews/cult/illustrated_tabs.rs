use crate::ui::{
    cult::{
        illustrated_tabs::{IllustratedTab, IllustratedTabs},
        light_grid::LightGrid,
    },
    elevenlabs::bar_visualizer::{AgentState, BarVisualizer},
    promptkit::response_stream::ResponseStream,
};
use incular::prelude::*;

pub fn preview() -> Widget {
    let tabs = [
        IllustratedTab::new("Text", "Ask, and read the answer as it comes", || {
            let answer = ResponseStream::new("Rayleigh scattering: air bends blue light the most.");
            let answer = SizedBox::new().width(240.0).child(answer);
            Center::new(answer).into()
        }),
        IllustratedTab::new("Images", "Draw what is described", || {
            LightGrid::default().into()
        }),
        IllustratedTab::new("Voice", "Talk instead of typing", || {
            let bars = BarVisualizer::new(AgentState::Thinking, Signal::new(Vec::new()));
            let bars = SizedBox::new().width(200.0).height(80.0).child(bars);
            Center::new(bars).into()
        })
        .badge("New"),
    ];
    Padding::new(
        EdgeInsets::all(24.0),
        IllustratedTabs::new("What it makes", Signal::new(1), tabs),
    )
    .into()
}
