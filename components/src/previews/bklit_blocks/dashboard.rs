use crate::ui::{
    bklit::{
        candlestick_chart::{Candle, CandlestickChart},
        dashboard::{Dashboard, Panel},
        funnel_chart::FunnelChart,
        profit_loss_line::ProfitLossLine,
        sparkline::Sparkline,
        stat_flow::StatFlow,
    },
    evilcharts::{bar_chart::BarChart, chart::Series, line_chart::LineChart, pie_chart::PieChart},
    table::{Table, TableCell, TableColumn},
};
use incular::prelude::*;

const WEEKS: [&str; 6] = ["1", "2", "3", "4", "5", "6"];

pub fn preview() -> Widget {
    let flow = |title: &str, values: [f32; 6], change: f32| {
        let values = WEEKS.into_iter().zip(values);
        let values = values.map(|(week, value)| (format!("Week {week}"), value));
        StatFlow::new(title, values).height(48.0).change(change)
    };
    let figures = [
        flow("Revenue", [31.0, 33.0, 32.0, 36.0, 41.0, 44.0], 12.4).unit("$"),
        flow(
            "New customers",
            [210.0, 224.0, 260.0, 251.0, 290.0, 312.0],
            8.1,
        ),
        flow("Active users", [4.1, 4.4, 4.3, 4.9, 5.2, 5.6], 6.7),
        flow("Cancelled", [18.0, 17.0, 21.0, 16.0, 14.0, 12.0], -3.2),
    ];
    let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug"];
    let revenue = [
        Series::new(
            "This year",
            [28.0, 31.0, 30.0, 34.0, 38.0, 37.0, 42.0, 46.0],
        ),
        Series::new(
            "Last year",
            [22.0, 24.0, 27.0, 26.0, 29.0, 31.0, 30.0, 33.0],
        ),
    ];
    let plans = [
        Series::new("Free", [120.0, 132.0, 151.0, 148.0]),
        Series::new("Team", [64.0, 71.0, 80.0, 92.0]),
        Series::new("Company", [12.0, 15.0, 19.0, 24.0]),
    ];
    let steps = [
        ("Signed up", 3_120.0),
        ("Made a project", 2_240.0),
        ("Invited someone", 1_310.0),
        ("Paid", 640.0),
    ];
    let quarters = ["Q1", "Q2", "Q3", "Q4"];
    let dashboard = Dashboard::new("Analytics")
        .cards(figures)
        .panels([
            Panel::new("Revenue", LineChart::new("Revenue", months, revenue))
                .description("In thousands, against last year")
                .share(3),
            Panel::new(
                "Activation",
                FunnelChart::new("From sign-up to payment", steps),
            )
            .description("In the last 30 days")
            .share(2),
        ])
        .panels([Panel::new(
            "Sign-ups by plan",
            BarChart::stacked("Sign-ups by plan", quarters, plans),
        )]);
    Padding::new(EdgeInsets::all(24.0), dashboard).into()
}

/// Prices, results and holdings
pub fn finance() -> Widget {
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
    let results = [
        ("Jan", 12.0),
        ("Feb", 8.0),
        ("Mar", -4.0),
        ("Apr", -11.0),
        ("May", 6.0),
        ("Jun", 14.0),
    ];
    let split = [("Shares", 62.0), ("Bonds", 24.0), ("Cash", 14.0)];
    let columns = [
        TableColumn::new("Holding").flex(2),
        TableColumn::new("Last week").fixed(120.0),
        TableColumn::new("Value").align_end(),
    ];
    let holdings = [
        ("Harbor Lines", [4.0, 5.0, 4.6, 5.4, 6.1], "$18,240"),
        ("Fieldnote", [7.0, 6.4, 6.6, 5.9, 5.2], "$9,115"),
        ("Northwind", [2.0, 2.2, 2.1, 2.6, 2.9], "$6,480"),
    ];
    let table = holdings.into_iter().fold(
        Table::new("Holdings", columns),
        |table, (name, week, value)| {
            let line = Sparkline::new(format!("{name} last week"), week).size(96.0, 24.0);
            table.row([
                TableCell::from(name),
                TableCell::from(Widget::from(line)),
                TableCell::from(value),
            ])
        },
    );
    let dashboard = Dashboard::new("Portfolio")
        .panels([
            Panel::new("Harbor Lines", CandlestickChart::new("Share price", days))
                .description("March")
                .share(3),
            Panel::new(
                "Allocation",
                PieChart::new("Allocation in percent", split).center("$33.8k", "in total"),
            )
            .description("In percent")
            .share(2),
        ])
        .panels([
            Panel::new(
                "Profit and loss",
                ProfitLossLine::new("Result by month", results),
            ),
            Panel::new("Holdings", table),
        ]);
    Padding::new(EdgeInsets::all(24.0), dashboard).into()
}
