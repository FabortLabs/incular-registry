# Approval card

Asks before something is done, and remembers the answer.

```sh
cargo incular add toolui/approval_card
```

- Works with incular 0.1.6
- Also adds: button, theme, toolui/panel

## Usage

```rust
use crate::ui::toolui::approval_card::{ApprovalCard, Decision};
use incular::prelude::*;

pub fn preview() -> Widget {
    let decision = Signal::new(None);
    let card = ApprovalCard::new("Send the invoice?", decision)
        .description("It goes out by email right away.")
        .facts([("To", "accounts@example.com"), ("Amount", "€1,240.00")])
        .labels("Send", "Not now")
        .on_decide(|decision| {
            if decision == Decision::Approved {
                // Send it here.
            }
        });
    SizedBox::new().width(400.0).child(card).into()
}
```

## Examples

### Destructive

```rust
use crate::ui::toolui::approval_card::ApprovalCard;
use incular::prelude::*;

pub fn destructive() -> Widget {
    let card = ApprovalCard::new("Delete the project?", Signal::new(None))
        .description("Its files go with it.")
        .labels("Delete", "Keep it")
        .destructive();
    SizedBox::new().width(400.0).child(card).into()
}
```

### After the answer

```rust
use crate::ui::toolui::approval_card::{ApprovalCard, Decision};
use incular::prelude::*;

pub fn decided() -> Widget {
    let card = ApprovalCard::new("Send the invoice?", Signal::new(Some(Decision::Approved)));
    SizedBox::new().width(400.0).child(card).into()
}
```

## ui/toolui/approval_card.rs

```rust
//! Asks before something is done, and remembers the answer.

use super::{
    super::{
        button::{Button, ButtonVariant},
        theme::Theme,
    },
    panel::{actions, fact, heading, panel, receipt, stack},
};
use incular::prelude::*;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Approved,
    Denied,
}

/// The decision is a signal you own: once it is set, the card shrinks to a
/// receipt.
#[derive(Clone)]
pub struct ApprovalCard {
    title: String,
    decision: Signal<Option<Decision>>,
    description: Option<String>,
    facts: Rc<[(String, String)]>,
    destructive: bool,
    labels: [String; 2],
    on_decide: Option<Rc<dyn Fn(Decision)>>,
}

impl ApprovalCard {
    #[must_use]
    pub fn new(title: impl Into<String>, decision: Signal<Option<Decision>>) -> Self {
        Self {
            title: title.into(),
            decision,
            description: None,
            facts: Rc::default(),
            destructive: false,
            labels: ["Approve".into(), "Deny".into()],
            on_decide: None,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Names and values that help to decide.
    #[must_use]
    pub fn facts(
        mut self,
        facts: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        self.facts = facts
            .into_iter()
            .map(|(name, value)| (name.into(), value.into()))
            .collect();
        self
    }

    /// For actions that delete or cannot be undone.
    #[must_use]
    pub fn destructive(mut self) -> Self {
        self.destructive = true;
        self
    }

    /// The buttons say "Approve" and "Deny" by default.
    #[must_use]
    pub fn labels(mut self, approve: impl Into<String>, deny: impl Into<String>) -> Self {
        self.labels = [approve.into(), deny.into()];
        self
    }

    #[must_use]
    pub fn on_decide(mut self, callback: impl Fn(Decision) + 'static) -> Self {
        self.on_decide = Some(Rc::new(callback));
        self
    }

    fn button(&self, decision: Decision) -> Widget {
        let [approve, deny] = &self.labels;
        let (label, variant) = match decision {
            Decision::Denied => (deny, ButtonVariant::Outline),
            Decision::Approved if self.destructive => (approve, ButtonVariant::Destructive),
            Decision::Approved => (approve, ButtonVariant::Primary),
        };
        let (signal, on_decide) = (self.decision.clone(), self.on_decide.clone());
        Button::new(label.clone())
            .variant(variant)
            .on_press(move || {
                signal.set(Some(decision));
                if let Some(on_decide) = &on_decide {
                    on_decide(decision);
                }
            })
            .into()
    }

    fn build(&self, theme: &Theme) -> Widget {
        if let Some(decision) = self.decision.get() {
            let approved = decision == Decision::Approved;
            let answer = if approved { "Approved" } else { "Denied" };
            return receipt(theme, approved, answer, &self.title);
        }
        let mut parts = vec![heading(theme, &self.title, self.description.as_deref())];
        if !self.facts.is_empty() {
            let facts = self.facts.iter();
            parts.push(stack(
                facts.map(|(name, value)| fact(theme, name, value)),
                8.0,
            ));
        }
        parts.push(actions([
            self.button(Decision::Denied),
            self.button(Decision::Approved),
        ]));
        panel(theme, &self.title, stack(parts, 16.0))
    }
}

impl From<ApprovalCard> for Widget {
    fn from(value: ApprovalCard) -> Self {
        Builder::new(move |context| value.build(&Theme::of(context))).into()
    }
}

// Adapted from Tool UI, <https://github.com/assistant-ui/tool-ui>, under the MIT License:
//
// Copyright (c) 2025 AgentbaseAI Inc.
//
// Permission is hereby granted, free of charge, to any person obtaining a copy
// of this software and associated documentation files (the "Software"), to
// deal in the Software without restriction, including without limitation the
// rights to use, copy, modify, merge, publish, distribute, sublicense, and/or
// sell copies of the Software, and to permit persons to whom the Software is
// furnished to do so, subject to the following conditions:
//
// The above copyright notice and this permission notice shall be included in
// all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
// IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
// FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
// AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
// LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING
// FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS
// IN THE SOFTWARE.
```
