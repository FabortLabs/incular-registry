# Pricing

Plans side by side, paid by the month or by the year.

```sh
cargo incular add pricing
```

- Works with incular 0.1.6
- Also adds: badge, button, icon, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::pricing::{Period, Plan, Pricing};
use incular::prelude::*;

pub fn preview() -> Widget {
    let plans = [
        Plan::new("Dinghy", "$0", "$0")
            .about("To try it out.")
            .features(["1 boat", "Tides for a day"])
            .action("Start"),
        Plan::new("Sloop", "$12", "$9")
            .about("For one crew.")
            .features(["5 boats", "Tides for a month", "Logbook"])
            .best(),
        Plan::new("Fleet", "$48", "$39")
            .about("For a harbour.")
            .features(["Any number of boats", "Tides for a year", "Roles"]),
    ];
    let pricing = Pricing::new(plans, Signal::new(Period::Year), |_| {}).saving("Save 20 %");
    Padding::new(EdgeInsets::all(24.0), pricing).into()
}
```

## ui/pricing.rs

```rust
//! Plans side by side, paid by the month or by the year.

use super::{
    badge::Badge,
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    pressable::Pressable,
    roving::Direction,
    roving_group::{Choice, RovingGroup},
    theme::Theme,
};
use incular::{prelude::*, widgets::IntrinsicHeight};
use std::rc::Rc;

/// How a plan is paid.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Period {
    #[default]
    Month,
    Year,
}

/// The prices are texts that you write, for a month in both cases.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Plan {
    name: String,
    about: String,
    prices: [String; 2],
    features: Vec<String>,
    action: String,
    best: bool,
}

impl Plan {
    /// `monthly` is the price of a month, and `yearly` that of a month in a
    /// year paid at once.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        monthly: impl Into<String>,
        yearly: impl Into<String>,
    ) -> Self {
        Self {
            name: name.into(),
            prices: [monthly.into(), yearly.into()],
            action: "Choose".into(),
            ..Self::default()
        }
    }

    #[must_use]
    pub fn about(mut self, about: impl Into<String>) -> Self {
        self.about = about.into();
        self
    }

    #[must_use]
    pub fn features(mut self, features: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.features = features.into_iter().map(Into::into).collect();
        self
    }

    /// What its button says. Defaults to `Choose`.
    #[must_use]
    pub fn action(mut self, action: impl Into<String>) -> Self {
        self.action = action.into();
        self
    }

    /// Makes it stand out.
    #[must_use]
    pub const fn best(mut self) -> Self {
        self.best = true;
        self
    }
}

/// The period is a signal you own. The plans are under each other where there
/// is no room for them side by side.
#[derive(Clone)]
pub struct Pricing {
    plans: Rc<[Plan]>,
    period: Signal<Period>,
    saving: String,
    on_choose: Rc<dyn Fn(usize)>,
}

impl Pricing {
    /// `on_choose` is told which plan, counted from 0.
    #[must_use]
    pub fn new(
        plans: impl IntoIterator<Item = Plan>,
        period: Signal<Period>,
        on_choose: impl Fn(usize) + 'static,
    ) -> Self {
        Self {
            plans: plans.into_iter().collect(),
            period,
            saving: String::new(),
            on_choose: Rc::new(on_choose),
        }
    }

    /// Stands next to `Yearly`, such as `Save 20 %`.
    #[must_use]
    pub fn saving(mut self, saving: impl Into<String>) -> Self {
        self.saving = saving.into();
        self
    }

    fn periods(&self, theme: &Theme, now: Period) -> Widget {
        let choices = [(Period::Month, "Monthly"), (Period::Year, "Yearly")];
        let chosen = choices.iter().position(|one| one.0 == now);
        let choices = choices.map(|(period, name)| {
            let signal = self.period.clone();
            Choice {
                enabled: true,
                control: Rc::new(move |on| segment(name, on)),
                on_select: Rc::new(move || {
                    signal.set(period);
                }),
            }
        });
        let row = |rows: Vec<Widget>| Row::new(rows).main_axis_size(MainAxisSize::Min).into();
        let group = RovingGroup::new(Direction::Horizontal, choices, chosen, row);
        let group = Container::new()
            .padding(EdgeInsets::all(3.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.muted)
                    .border_radius(BorderRadius::circular(theme.radius + 3.0)),
            )
            .child(group);
        let group = Semantics::new(group)
            .role(SemanticRole::RadioGroup)
            .label("How to pay")
            .container(true)
            .explicit_child_nodes(true);
        let mut parts = vec![Widget::from(group)];
        if !self.saving.is_empty() {
            parts.push(Badge::new(self.saving.clone()).into());
        }
        Wrap::new(parts)
            .cross_axis_alignment(WrapCrossAlignment::Center)
            .spacing(10.0)
            .run_spacing(8.0)
            .into()
    }

    fn plan(&self, theme: &Theme, index: usize, plan: &Plan, now: Period) -> Widget {
        let strong = Theme::title(theme.card_foreground);
        let mut head = vec![Widget::from(Expanded::new(
            Text::new(plan.name.clone()).style(strong),
        ))];
        if plan.best {
            head.push(Badge::new("Most chosen").into());
        }
        let price = match now {
            Period::Month => &plan.prices[0],
            Period::Year => &plan.prices[1],
        };
        let price = Text::new(price.clone()).style(
            Theme::text(theme.card_foreground)
                .font_size(34.0)
                .font_weight(FontWeight::SEMI_BOLD)
                .line_height(Some(1.2)),
        );
        let quiet = Theme::text(theme.muted_foreground);
        let price = Row::new([price, Text::new("a month").style(quiet.clone())])
            .main_axis_size(MainAxisSize::Min)
            .cross_axis_alignment(CrossAxisAlignment::End)
            .spacing(6.0);
        let features = plan.features.iter().map(|feature| {
            let text = Text::new(feature.clone()).style(Theme::text(theme.card_foreground));
            Row::new([
                icon(Glyph::Check, 16.0, theme.muted_foreground),
                Expanded::new(text).into(),
            ])
            .cross_axis_alignment(CrossAxisAlignment::Start)
            .spacing(8.0)
        });
        let features = Column::new(features)
            .main_axis_size(MainAxisSize::Min)
            .spacing(8.0);
        let choose = self.on_choose.clone();
        let button = Button::new(plan.action.clone())
            .variant(if plan.best {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Outline
            })
            .on_press(move || choose(index));
        let parts = Column::new([
            Widget::from(Row::new(head).spacing(8.0)),
            Text::new(plan.about.clone()).style(quiet).into(),
            price.into(),
            button.into(),
            features.into(),
        ])
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(16.0);
        let edge = if plan.best {
            Border::new(2.0, theme.primary)
        } else {
            Border::new(1.0, theme.border)
        };
        let card = Container::new()
            .padding(EdgeInsets::all(22.0))
            .decoration(
                BoxDecoration::new()
                    .color(theme.card)
                    .border(edge)
                    .border_radius(BorderRadius::circular(theme.radius * 1.5)),
            )
            .child(parts);
        Semantics::new(card)
            .role(SemanticRole::Group)
            .label(plan.name.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn build(&self, theme: &Theme, width: f32) -> Widget {
        const NARROW: f32 = 220.0;
        const GAP: f32 = 16.0;
        let now = self.period.get();
        let plans = self.plans.iter().enumerate();
        let plans = plans.map(|(index, plan)| self.plan(theme, index, plan, now));
        let plans: Vec<Widget> = plans.collect();
        let beside = plans.iter().fold(-GAP, |sum, _| sum + NARROW + GAP) <= width;
        let plans: Widget = if beside {
            let plans = plans.into_iter().map(Expanded::new);
            let row = Row::new(plans)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(GAP);
            IntrinsicHeight::new(row).into()
        } else {
            Column::new(plans)
                .main_axis_size(MainAxisSize::Min)
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .spacing(GAP)
                .into()
        };
        Column::new([self.periods(theme, now), plans])
            .main_axis_size(MainAxisSize::Min)
            .spacing(24.0)
            .into()
    }
}

fn segment(name: &'static str, on: bool) -> Pressable {
    Pressable::new(name, move |theme, state| {
        let ink = if on || state.hovered {
            theme.foreground
        } else {
            theme.muted_foreground
        };
        let mut back = BoxDecoration::new().border_radius(BorderRadius::circular(theme.radius));
        if on {
            back = back.color(theme.background).box_shadow(Theme::elevation());
        }
        Container::new()
            .padding(EdgeInsets::symmetric(14.0, 6.0))
            .decoration(back)
            .child(Text::new(name).style(Theme::label(ink)))
            .into()
    })
    .semantics(move |semantics| semantics.role(SemanticRole::Radio).checked(on))
}

impl From<Pricing> for Widget {
    fn from(value: Pricing) -> Self {
        LayoutBuilder::new(move |context, room| value.build(&Theme::of(context), room.max_width()))
            .into()
    }
}
```
