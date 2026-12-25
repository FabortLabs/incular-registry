# Phone input

A phone number field with a choice of country.

```sh
cargo incular add phone_input
```

- Works with incular 0.1.6
- Also adds: input, input_mask, select

## Usage

```rust
use crate::ui::phone_input::{COUNTRIES, PhoneInput};
use incular::prelude::*;

pub fn preview() -> Widget {
    let country = COUNTRIES
        .iter()
        .find(|country| country.name == "United States");
    let number = TextEditingController::with_text("(555) 010-0123");
    PhoneInput::new("Phone number", Signal::new(country.copied()), number).into()
}
```

## Examples

### Some countries

`countries` limits the list to where you do business.

```rust
use crate::ui::phone_input::{COUNTRIES, PhoneInput};
use incular::prelude::*;

pub fn countries() -> Widget {
    let shown = COUNTRIES
        .iter()
        .filter(|country| ["Germany", "France"].contains(&country.name))
        .copied();
    PhoneInput::new("Phone", Signal::new(None), TextEditingController::new())
        .countries(shown)
        .into()
}
```

### Invalid

```rust
use crate::ui::phone_input::{COUNTRIES, PhoneInput};
use incular::prelude::*;

pub fn invalid() -> Widget {
    let country = COUNTRIES.iter().find(|country| country.name == "Germany");
    let number = TextEditingController::with_text("12");
    PhoneInput::new("Mobile", Signal::new(country.copied()), number)
        .invalid(true)
        .into()
}
```

### Disabled

```rust
use crate::ui::phone_input::PhoneInput;
use incular::prelude::*;

pub fn disabled() -> Widget {
    let number = TextEditingController::new();
    PhoneInput::new("Fax", Signal::new(None), number)
        .enabled(false)
        .into()
}
```

## ui/phone_input.rs

```rust
//! A phone number field with a choice of country.

use super::{
    input::Input,
    input_mask::{format_masked, input_mask, unmask},
    select::{Select, SelectOption},
};
use incular::prelude::*;
use std::rc::Rc;

/// A country a phone number can belong to.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Country {
    pub name: &'static str,
    /// The digits after the plus sign.
    pub calling_code: &'static str,
    /// How the national number is written, with `#` for each digit.
    pub mask: &'static str,
}

/// A few countries to start from; supply your own list for those you serve.
///
/// Numbers are written without the leading
/// zero some countries dial at home, and masks have room for the longest
/// common number.
pub const COUNTRIES: &[Country] = &[
    country("Australia", "61", "### ### ###"),
    country("Brazil", "55", "(##) #####-####"),
    country("France", "33", "# ## ## ## ##"),
    country("Germany", "49", "### #########"),
    country("India", "91", "##### #####"),
    country("Japan", "81", "##-####-####"),
    country("Mexico", "52", "## #### ####"),
    country("Spain", "34", "### ### ###"),
    country("United Kingdom", "44", "#### ######"),
    country("United States", "1", "(###) ###-####"),
];

const fn country(name: &'static str, calling_code: &'static str, mask: &'static str) -> Country {
    Country {
        name,
        calling_code,
        mask,
    }
}

impl Country {
    /// `number` as international dialling needs it, such as `+15550100`. It
    /// is not checked for being complete.
    #[must_use]
    pub fn international(&self, number: &str) -> String {
        format!("+{}{}", self.calling_code, unmask(self.mask, number))
    }
}

/// A country and a national number, in a signal and controller you own.
#[derive(Clone)]
pub struct PhoneInput {
    label: String,
    country: Signal<Option<Country>>,
    number: TextEditingController,
    countries: Rc<[Country]>,
    enabled: bool,
    invalid: bool,
}

impl PhoneInput {
    /// `label` is the accessible name of the number; it is not drawn.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        country: Signal<Option<Country>>,
        number: TextEditingController,
    ) -> Self {
        Self {
            label: label.into(),
            country,
            number,
            countries: COUNTRIES.into(),
            enabled: true,
            invalid: false,
        }
    }

    /// The countries to choose from, in place of [`COUNTRIES`].
    #[must_use]
    pub fn countries(mut self, countries: impl IntoIterator<Item = Country>) -> Self {
        self.countries = countries.into_iter().collect();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    #[must_use]
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    fn build(&self) -> Widget {
        let country = self.country.get();
        let options = self.countries.iter().map(|country| {
            let label = format!("{} +{}", country.name, country.calling_code);
            SelectOption::new(*country, label)
        });
        let number = self.number.clone();
        let select = Select::new("Country", self.country.clone(), options)
            .placeholder("Country")
            .enabled(self.enabled)
            .on_change(move |chosen| {
                // Whatever the old mask was, only the digits are kept.
                let digits: String = number.text().chars().filter(char::is_ascii_digit).collect();
                number.set_text(format_masked(chosen.mask, &digits));
            });
        // Without a country the digits stay as typed, up to the longest
        // number there is.
        let mask = country.map_or("###############", |country| country.mask);
        let field = Input::new(self.label.clone(), self.number.clone())
            .placeholder(mask.replace('#', "0"))
            .enabled(self.enabled && country.is_some())
            .invalid(self.invalid);
        Row::new([
            Widget::from(SizedBox::new().width(176.0).child(select)),
            Expanded::new(input_mask(mask, field)).into(),
        ])
        .spacing(8.0)
        .into()
    }
}

impl From<PhoneInput> for Widget {
    fn from(value: PhoneInput) -> Self {
        Builder::new(move |_| value.build()).into()
    }
}
```
