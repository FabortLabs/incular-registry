use crate::ui::bklit::candlestick_chart::{Candle, CandlestickChart};
use incular::prelude::*;

pub fn preview() -> Widget {
    let days = [
        ("2", Candle::new(182.0, 188.0, 180.0, 186.0)),
        ("3", Candle::new(186.0, 191.0, 184.0, 190.0)),
        ("4", Candle::new(190.0, 192.0, 183.0, 185.0)),
        ("5", Candle::new(185.0, 187.0, 178.0, 180.0)),
        ("6", Candle::new(180.0, 189.0, 179.0, 188.0)),
        ("9", Candle::new(188.0, 196.0, 187.0, 195.0)),
        ("10", Candle::new(195.0, 199.0, 192.0, 193.0)),
        ("11", Candle::new(193.0, 201.0, 191.0, 200.0)),
    ];
    CandlestickChart::new("Share price in March", days).into()
}
