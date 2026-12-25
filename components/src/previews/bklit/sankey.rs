use crate::ui::bklit::sankey::Sankey;
use incular::prelude::*;

pub fn preview() -> Widget {
    let flows = [
        ("Search", "Home", 420.0),
        ("Search", "Pricing", 180.0),
        ("Ads", "Pricing", 240.0),
        ("Ads", "Home", 90.0),
        ("Home", "Sign-up", 260.0),
        ("Home", "Left", 250.0),
        ("Pricing", "Sign-up", 310.0),
        ("Pricing", "Left", 110.0),
    ];
    Sankey::new("How people reach the sign-up", flows).into()
}
