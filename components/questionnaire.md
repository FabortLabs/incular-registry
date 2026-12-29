# Questionnaire

Questions one at a time, with choices, room for an answer of one's own, and a way back.

```sh
cargo incular add questionnaire
```

- Works with incular 0.1.6
- Also adds: button, icon, input, pressable, roving, roving_group, theme

## Usage

```rust
use crate::ui::questionnaire::{Choice, Question, Questionnaire};
use incular::prelude::*;

pub fn preview() -> Widget {
    Questionnaire::new(
        "About your trip",
        [
            Question::one(
                "How do you want to travel?",
                [
                    Choice::new("Train").description("Slower, with a view"),
                    Choice::new("Plane").description("Two hours, door to door six"),
                    Choice::new("Car"),
                ],
            )
            .other("Something else"),
            Question::several(
                "What should we book?",
                [
                    Choice::new("A place to stay"),
                    Choice::new("Tickets for the museum"),
                    Choice::new("A table for dinner"),
                ],
            )
            .description("Choose as many as you like.")
            .optional(),
            Question::text("What should we know?", "Allergies, dates, wishes"),
        ],
    )
    .submit("Plan it")
    .into()
}

/// Several answers
pub fn several() -> Widget {
    Questionnaire::new(
        "Topics",
        [Question::several(
            "Which topics interest you?",
            ["Design", "Engineering", "Research"].map(Choice::new),
        )],
    )
    .submit("Save")
    .into()
}

/// In one's own words
pub fn text() -> Widget {
    Questionnaire::new(
        "Feedback",
        [
            Question::text("What could be better?", "Tell us in a sentence")
                .description("We read every answer."),
        ],
    )
    .submit("Send")
    .into()
}
```

## Examples

### Several answers

```rust
use crate::ui::questionnaire::{Choice, Question, Questionnaire};
use incular::prelude::*;

pub fn several() -> Widget {
    Questionnaire::new(
        "Topics",
        [Question::several(
            "Which topics interest you?",
            ["Design", "Engineering", "Research"].map(Choice::new),
        )],
    )
    .submit("Save")
    .into()
}
```

### In one's own words

```rust
use crate::ui::questionnaire::{Question, Questionnaire};
use incular::prelude::*;

pub fn text() -> Widget {
    Questionnaire::new(
        "Feedback",
        [
            Question::text("What could be better?", "Tell us in a sentence")
                .description("We read every answer."),
        ],
    )
    .submit("Send")
    .into()
}
```

## ui/questionnaire.rs

```rust
//! Questions one at a time, with choices, room for an answer of one's own,
//! and a way back.

use super::{
    button::{Button, ButtonVariant},
    icon::{Glyph, icon},
    input::Input,
    pressable::{Interaction, Pressable},
    roving::Direction,
    roving_group::{Choice as Rove, RovingGroup},
    theme::Theme,
};
use incular::{gestures::KeyEventResult, prelude::*};
use std::rc::Rc;

/// An answer to choose.
#[derive(Clone, Debug)]
pub struct Choice {
    label: String,
    description: Option<String>,
}

impl Choice {
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            description: None,
        }
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind {
    One,
    Several,
    Text,
}

#[derive(Clone, Debug)]
pub struct Question {
    title: String,
    description: Option<String>,
    kind: Kind,
    choices: Rc<[Choice]>,
    /// The placeholder of the text field, if there is one.
    text: Option<String>,
    optional: bool,
}

impl Question {
    fn with(kind: Kind, title: String, choices: Rc<[Choice]>, text: Option<String>) -> Self {
        Self {
            title,
            description: None,
            kind,
            choices,
            text,
            optional: false,
        }
    }

    /// A question with one answer.
    #[must_use]
    pub fn one(title: impl Into<String>, choices: impl IntoIterator<Item = Choice>) -> Self {
        let choices = choices.into_iter().collect();
        Self::with(Kind::One, title.into(), choices, None)
    }

    /// A question with any number of answers.
    #[must_use]
    pub fn several(title: impl Into<String>, choices: impl IntoIterator<Item = Choice>) -> Self {
        let choices = choices.into_iter().collect();
        Self::with(Kind::Several, title.into(), choices, None)
    }

    /// A question that people answer in their own words.
    #[must_use]
    pub fn text(title: impl Into<String>, placeholder: impl Into<String>) -> Self {
        let text = Some(placeholder.into());
        Self::with(Kind::Text, title.into(), Rc::new([]), text)
    }

    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds a text field under the choices, for another answer.
    #[must_use]
    pub fn other(mut self, placeholder: impl Into<String>) -> Self {
        self.text = Some(placeholder.into());
        self
    }

    /// Lets people skip the question.
    #[must_use]
    pub fn optional(mut self) -> Self {
        self.optional = true;
        self
    }
}

/// What someone answered to one question.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Response {
    /// The places of the choices.
    pub chosen: Vec<usize>,
    pub text: String,
}

type OnSubmit = Rc<dyn Fn(&[Response])>;

/// It keeps the answers to every question until it is submitted.
///
/// While the focus is on a choice, the number keys choose too.
#[derive(Clone)]
pub struct Questionnaire {
    label: String,
    questions: Rc<[Question]>,
    submit: String,
    on_submit: Option<OnSubmit>,
}

/// The answer to one question so far.
struct Answer {
    chosen: Signal<Vec<usize>>,
    text: TextEditingController,
}

impl Answer {
    fn response(&self) -> Response {
        Response {
            chosen: self.chosen.get_untracked(),
            text: self.text.text().trim().to_owned(),
        }
    }

    fn clear(&self) {
        self.chosen.set(Vec::new());
        self.text.clear();
    }
}

struct Local {
    at: Signal<usize>,
    answers: Rc<[Answer]>,
    /// Whether someone tried to go on without an answer.
    missing: Signal<bool>,
}

impl Questionnaire {
    /// `label` names it for assistive technology.
    #[must_use]
    pub fn new(label: impl Into<String>, questions: impl IntoIterator<Item = Question>) -> Self {
        Self {
            label: label.into(),
            questions: questions.into_iter().collect(),
            submit: "Submit".to_owned(),
            on_submit: None,
        }
    }

    /// The label of the last button.
    #[must_use]
    pub fn submit(mut self, label: impl Into<String>) -> Self {
        self.submit = label.into();
        self
    }

    /// Called with an answer for each question. A skipped one is empty.
    #[must_use]
    pub fn on_submit(mut self, callback: impl Fn(&[Response]) + 'static) -> Self {
        self.on_submit = Some(Rc::new(callback));
        self
    }

    fn build(&self, theme: &Theme, local: &Local) -> Widget {
        let at = local.at.get();
        let Some((question, answer)) = self.questions.get(at).zip(local.answers.get(at)) else {
            return SizedBox::shrink().into();
        };
        let place = format!("Question {} of {}", at + 1, self.questions.len());
        let place = Text::new(place)
            .style(Theme::small(theme.muted_foreground).font_weight(FontWeight::MEDIUM));
        let mut parts: Vec<Widget> = vec![place.into(), heading(theme, question)];
        let missing = local.missing.get();
        // A key per question: focus must not stay on an old answer.
        parts.push(
            KeyedSubtree::new(ValueKey::new(at), fields(question, answer, &local.missing)).into(),
        );
        if missing {
            let error = Text::new(match question.kind {
                Kind::Text => "Write an answer to go on.",
                Kind::One | Kind::Several => "Choose an answer to go on.",
            });
            let error = error.style(Theme::text(theme.destructive_text()));
            parts.push(Semantics::new(error).live_region(true).into());
        }
        parts.push(self.buttons(local, at));
        Semantics::new(column(parts, 16.0))
            .role(SemanticRole::Group)
            .label(self.label.clone())
            .container(true)
            .explicit_child_nodes(true)
            .into()
    }

    fn buttons(&self, local: &Local, at: usize) -> Widget {
        let mut buttons: Vec<Widget> = Vec::new();
        if at > 0 {
            let (signal, missing) = (local.at.clone(), local.missing.clone());
            let back = Button::new("Previous")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    missing.set(false);
                    signal.set(at - 1);
                });
            buttons.push(back.into());
        }
        buttons.push(Expanded::new(SizedBox::shrink()).into());
        let optional = self.questions[at].optional;
        if optional {
            let (go_on, answers) = (self.go_on(local, at), local.answers.clone());
            let skip = Button::new("Skip")
                .variant(ButtonVariant::Outline)
                .on_press(move || {
                    if let Some(answer) = answers.get(at) {
                        answer.clear();
                    }
                    go_on();
                });
            buttons.push(skip.into());
        }
        let last = at + 1 == self.questions.len();
        let (go_on, answers) = (self.go_on(local, at), local.answers.clone());
        let missing = local.missing.clone();
        let next = Button::new(if last { &self.submit } else { "Next" }).on_press(move || {
            let answered = answers
                .get(at)
                .is_some_and(|answer| answer.response() != Response::default());
            if answered || optional {
                go_on();
            } else {
                missing.set(true);
            }
        });
        buttons.push(next.into());
        Row::new(buttons).spacing(8.0).into()
    }

    /// Goes to the next question, or submits after the last.
    fn go_on(&self, local: &Local, at: usize) -> impl Fn() + 'static {
        let last = at + 1 == self.questions.len();
        let (signal, missing) = (local.at.clone(), local.missing.clone());
        let (answers, on_submit) = (local.answers.clone(), self.on_submit.clone());
        move || {
            missing.set(false);
            if !last {
                signal.set(at + 1);
            } else if let Some(on_submit) = &on_submit {
                let answers: Vec<Response> = answers.iter().map(Answer::response).collect();
                on_submit(&answers);
            }
        }
    }
}

impl From<Questionnaire> for Widget {
    fn from(value: Questionnaire) -> Self {
        let count = value.questions.len();
        Self::with_mounted_value(
            move || Local {
                at: Signal::new(0),
                answers: (0..count)
                    .map(|_| Answer {
                        chosen: Signal::new(Vec::new()),
                        text: TextEditingController::new(),
                    })
                    .collect(),
                missing: Signal::new(false),
            },
            move |local, context| value.build(&Theme::of(context), local),
        )
    }
}

fn column(children: Vec<Widget>, spacing: f32) -> Widget {
    Column::new(children)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .spacing(spacing)
        .into()
}

fn heading(theme: &Theme, question: &Question) -> Widget {
    let title = Text::new(question.title.clone()).style(Theme::title(theme.foreground));
    let mut lines: Vec<Widget> = vec![Semantics::new(title).header(true).into()];
    lines.extend(question.description.clone().map(|description| {
        Text::new(description)
            .style(Theme::text(theme.muted_foreground))
            .into()
    }));
    column(lines, 4.0)
}

/// The choices and the text field.
fn fields(question: &Question, answer: &Answer, missing: &Signal<bool>) -> Widget {
    let mut parts: Vec<Widget> = Vec::new();
    if !question.choices.is_empty() {
        parts.push(choices(question, answer, missing));
    }
    parts.extend(question.text.clone().map(|placeholder| {
        let label = match question.kind {
            Kind::Text => question.title.clone(),
            Kind::One | Kind::Several => "Another answer".to_owned(),
        };
        let (one, missing) = (question.kind == Kind::One, missing.clone());
        let chosen = answer.chosen.clone();
        Input::new(label, answer.text.clone())
            .placeholder(placeholder)
            .invalid(missing.get())
            .on_change(move |text| {
                missing.set(false);
                if one && !text.trim().is_empty() {
                    chosen.set(Vec::new());
                }
            })
            .into()
    }));
    column(parts, 8.0)
}

fn choices(question: &Question, answer: &Answer, missing: &Signal<bool>) -> Widget {
    let chosen = answer.chosen.get();
    let one = question.kind == Kind::One;
    let choose: Rc<dyn Fn(usize)> = {
        let (signal, text) = (answer.chosen.clone(), answer.text.clone());
        let missing = missing.clone();
        Rc::new(move |index| {
            missing.set(false);
            if one {
                signal.set(vec![index]);
                text.clear();
                return;
            }
            signal.update(|chosen| {
                if let Some(place) = chosen.iter().position(|other| *other == index) {
                    chosen.remove(place);
                } else {
                    chosen.push(index);
                    chosen.sort_unstable();
                }
            });
        })
    };
    let rows = question.choices.iter().enumerate();
    let rows: Widget = if one {
        let rows = rows.map(|(index, choice)| {
            let (choose, choice) = (choose.clone(), choice.clone());
            Rove {
                enabled: true,
                control: Rc::new(move |selected| control(&choice, index, true, selected)),
                on_select: Rc::new(move || choose(index)),
            }
        });
        let selected = chosen.first().copied();
        RovingGroup::new(Direction::Vertical, rows, selected, |controls| {
            column(controls, 8.0)
        })
        .into()
    } else {
        let rows = rows.map(|(index, choice)| {
            let choose = choose.clone();
            control(choice, index, false, chosen.contains(&index))
                .on_press(move || choose(index))
                .into()
        });
        column(rows.collect(), 8.0)
    };
    let count = question.choices.len();
    let numbered = Focus::new(rows)
        .can_request_focus(false)
        .skip_traversal(true)
        .include_semantics(false)
        .on_key_event(move |_, event| {
            let number = match &event.key {
                KeyboardKey::Character(typed) if event.state.is_down() => typed.parse().ok(),
                _ => None,
            };
            let Some(number) = number.filter(|number| (1..=count).contains(number)) else {
                return KeyEventResult::Ignored;
            };
            choose(number - 1);
            KeyEventResult::Handled
        });
    Semantics::new(numbered)
        .role(if one {
            SemanticRole::RadioGroup
        } else {
            SemanticRole::Group
        })
        .label(question.title.clone())
        .container(true)
        .explicit_child_nodes(true)
        .into()
}

/// A choice in its frame, with its number at the end.
fn control(choice: &Choice, index: usize, one: bool, selected: bool) -> Pressable {
    let drawn = choice.clone();
    let description = choice.description.clone();
    Pressable::new(choice.label.clone(), move |theme, state| {
        draw(theme, &drawn, index, one, selected, state)
    })
    .semantics(move |semantics| {
        let semantics = if one {
            semantics.role(SemanticRole::Radio)
        } else {
            semantics.role(SemanticRole::Checkbox)
        };
        let semantics = semantics.checked(selected);
        match description.clone() {
            Some(description) => semantics.description(description),
            None => semantics,
        }
    })
}

fn draw(
    theme: &Theme,
    choice: &Choice,
    index: usize,
    one: bool,
    selected: bool,
    state: Interaction,
) -> Widget {
    const MARK: f32 = 16.0;
    let (fill, border) = if selected {
        (theme.primary, theme.primary)
    } else {
        (Color::TRANSPARENT, theme.input)
    };
    let mark: Widget = match (selected, one) {
        (false, _) => SizedBox::shrink().into(),
        (true, true) => icon(Glyph::Dot, MARK / 2.0, theme.primary_foreground),
        (true, false) => icon(Glyph::Check, MARK - 4.0, theme.primary_foreground),
    };
    let radius = if one { MARK / 2.0 } else { 4.0 };
    let mark = Container::new()
        .width(MARK)
        .height(MARK)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, border))
                .border_radius(BorderRadius::circular(radius)),
        )
        .child(mark);
    let label = Text::new(choice.label.clone()).style(Theme::text(theme.foreground));
    let mut lines: Vec<Widget> = vec![label.into()];
    lines.extend(choice.description.clone().map(|description| {
        Text::new(description)
            .style(Theme::text(theme.muted_foreground))
            .into()
    }));
    let text = Column::new(lines)
        .main_axis_size(MainAxisSize::Min)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(2.0);
    let top = |child: Widget| Padding::new(EdgeInsets::only(0.0, 2.0, 0.0, 0.0), child);
    let mut parts: Vec<Widget> = vec![top(mark.into()).into(), Expanded::new(text).into()];
    // There is a key for no more than nine.
    if index < 9 {
        parts.push(number(theme, index + 1));
    }
    let row = Row::new(parts)
        .cross_axis_alignment(CrossAxisAlignment::Start)
        .spacing(10.0);
    let fill = if selected || state.hovered || state.pressed {
        theme.muted
    } else {
        Color::TRANSPARENT
    };
    let border = if selected { theme.primary } else { theme.input };
    Container::new()
        .padding(EdgeInsets::symmetric(12.0, 11.0))
        .decoration(
            BoxDecoration::new()
                .color(fill)
                .border(Border::new(1.0, border))
                .border_radius(BorderRadius::circular(theme.radius)),
        )
        .child(row)
        .into()
}

fn number(theme: &Theme, number: usize) -> Widget {
    let style = Theme::small(theme.muted_foreground).font_size(11.0);
    Container::new()
        .width(20.0)
        .height(20.0)
        .alignment(Alignment::CENTER)
        .decoration(
            BoxDecoration::new()
                .color(theme.background)
                .border(Border::new(1.0, theme.border))
                .border_radius(BorderRadius::circular(4.0)),
        )
        .child(Text::new(number.to_string()).style(style))
        .into()
}
```
