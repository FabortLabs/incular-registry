//! A text field that suggests ways to complete what is typed.

use super::{
    input::Input,
    option_list::{ListOption, OptionList, OptionListState},
    popup::Popup,
    theme::Theme,
};
use incular::{prelude::*, widgets::BuildContext};
use std::rc::Rc;

/// A text field with suggestions that edits a [`TextEditingController`] you
/// own. Any text is allowed; use a combobox when it has to be an option.
#[derive(Clone)]
pub struct Autocomplete {
    label: String,
    controller: TextEditingController,
    suggestions: Rc<[String]>,
    placeholder: String,
    enabled: bool,
    on_choose: Option<Rc<dyn Fn(String)>>,
}

/// The state one mounted field keeps between builds.
#[derive(Clone)]
struct Local {
    popup: MenuController,
    list: OptionListState,
}

impl Autocomplete {
    /// `label` is the accessible name; it is not drawn.
    #[must_use]
    pub fn new(
        label: impl Into<String>,
        controller: TextEditingController,
        suggestions: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            label: label.into(),
            controller,
            suggestions: suggestions.into_iter().map(Into::into).collect(),
            placeholder: String::new(),
            enabled: true,
            on_choose: None,
        }
    }

    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Called with the suggestion the user picks.
    #[must_use]
    pub fn on_choose(mut self, callback: impl Fn(String) + 'static) -> Self {
        self.on_choose = Some(Rc::new(callback));
        self
    }

    /// The suggestions for the text typed so far.
    fn list(&self, local: &Local) -> OptionList {
        let options = self.suggestions.iter().map(|suggestion| {
            let (text, controller) = (suggestion.clone(), self.controller.clone());
            let (popup, on_choose) = (local.popup.clone(), self.on_choose.clone());
            ListOption::new(suggestion.clone(), move || {
                controller.set_value(incular::text::TextEditingValue::new(text.clone()));
                popup.close();
                if let Some(on_choose) = &on_choose {
                    on_choose(text.clone());
                }
            })
        });
        OptionList::new(options, &self.controller.text(), local.list.clone())
    }

    fn on_key(&self, local: &Local, event: &KeyboardEvent) -> bool {
        let list = self.list(local);
        if local.popup.is_open() {
            return match event.code {
                Code::Escape => {
                    local.popup.close();
                    true
                }
                Code::Tab => {
                    // Close, and let the key move focus on as usual.
                    local.popup.close();
                    false
                }
                _ => list.on_key(event),
            };
        }
        if event.code == Code::ArrowDown && !list.is_empty() {
            local.list.highlight(list.first());
            local.popup.open(None);
            return true;
        }
        false
    }

    fn on_change(&self, local: &Local) {
        // Nothing is highlighted, so Enter keeps the text as typed.
        local.list.highlight(None);
        if self.controller.text().is_empty() || self.list(local).is_empty() {
            local.popup.close();
        } else if !local.popup.is_open() {
            local.popup.open(None);
        }
    }

    fn build(&self, local: &Local, context: &BuildContext<'_>) -> Widget {
        let (key, key_local) = (self.clone(), local.clone());
        let (change, change_local) = (self.clone(), local.clone());
        let field = Input::new(self.label.clone(), self.controller.clone())
            .placeholder(self.placeholder.clone())
            .enabled(self.enabled)
            .on_key(move |event| key.on_key(&key_local, event))
            .on_change(move |_| change.on_change(&change_local));
        let (shown, shown_local) = (self.clone(), local.clone());
        Popup::new(local.popup.clone(), field, move |context| {
            let theme = Theme::of(context);
            Container::new()
                .constraints(Constraints::new(0.0, 280.0, 0.0, f32::INFINITY))
                .decoration(theme.popover_decoration())
                .child(shown.list(&shown_local).view(&shown.label, &theme))
                .into()
        })
        .match_width(true)
        .build(context)
    }
}

impl From<Autocomplete> for Widget {
    fn from(value: Autocomplete) -> Self {
        Self::with_mounted_value_and_deactivate(
            || Local {
                popup: MenuController::new(),
                list: OptionListState::default(),
            },
            move |local, context| value.build(local, context),
            |local| local.popup.close(),
        )
    }
}
