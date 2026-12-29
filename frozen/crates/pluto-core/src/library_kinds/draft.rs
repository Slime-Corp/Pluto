//! A kind that the owner adds, or changes: its name, the sheet it is drawn on, and what the agent
//! must keep in mind each time. What the server would refuse is said before it is asked.

use super::{Call, Kind, State};

/// Characters at most, as the server counts them.
pub const LONGEST_NAME: usize = 24;
pub const LONGEST_RULE: usize = 500;

/// What is typed, until the server took it.
#[derive(Clone, Debug, PartialEq)]
pub struct Draft {
    /// The kind as it was, when it is not a new one.
    of: Option<Kind>,
    pub name: String,
    /// The id of a shape.
    pub shape: String,
    pub rule: String,
}

/// As the server keeps it.
fn on_one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Draft {
    /// A new kind, drawn on a screen until another sheet is chosen.
    pub fn new(state: &State) -> Self {
        let mut shapes = state.shapes.iter();
        let screen = shapes.find(|shape| shape.id == "wide");
        let shape = screen.or_else(|| state.shapes.first());
        Self {
            of: None,
            name: String::new(),
            shape: shape.map(|shape| shape.id.clone()).unwrap_or_default(),
            rule: String::new(),
        }
    }

    pub fn change(kind: &Kind) -> Self {
        Self {
            name: kind.name.clone(),
            shape: kind.shape.clone(),
            rule: kind.rule.clone(),
            of: Some(kind.clone()),
        }
    }

    pub fn is_new(&self) -> bool {
        self.of.is_none()
    }

    /// What to ask the server; `None` when nothing was changed, and why it cannot be asked.
    pub fn call(&self) -> Result<Option<Call>, String> {
        let (name, rule) = (on_one_line(&self.name), on_one_line(&self.rule));
        if name.is_empty() {
            return Err("Give the kind a name.".into());
        }
        if name.chars().count() > LONGEST_NAME {
            return Err(format!("A name has {LONGEST_NAME} characters at most."));
        }
        if rule.chars().count() > LONGEST_RULE {
            return Err(format!(
                "What to keep in mind has {LONGEST_RULE} characters at most."
            ));
        }
        let shape = self.shape.clone();
        let Some(of) = &self.of else {
            return Ok(Some(Call::Add { name, shape, rule }));
        };
        let changed = |now: String, was: &str| (now != was).then_some(now);
        let (name, shape, rule) = (
            changed(name, &of.name),
            changed(shape, &of.shape),
            changed(rule, &of.rule),
        );
        let same = name.is_none() && shape.is_none() && rule.is_none();
        Ok((!same).then(|| Call::Change {
            id: of.id.clone(),
            name,
            shape,
            rule,
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::state;
    use super::*;

    #[test]
    fn a_new_kind_needs_a_name_within_the_limits() {
        let mut draft = Draft::new(&state());
        assert_eq!(draft.call(), Err("Give the kind a name.".into()));
        draft.name = "é".repeat(LONGEST_NAME + 1);
        assert_eq!(
            draft.call(),
            Err("A name has 24 characters at most.".into())
        );
        draft.name = "  A   menu ".into();
        draft.rule = "x".repeat(LONGEST_RULE + 1);
        assert!(draft.call().is_err());
        draft.rule = "Prices\non the right. ".into();
        let added = Call::Add {
            name: "A menu".into(),
            shape: "wide".into(),
            rule: "Prices on the right.".into(),
        };
        assert_eq!(draft.call(), Ok(Some(added)));
    }

    #[test]
    fn a_change_asks_only_for_what_was_changed() {
        let state = state();
        let mut draft = Draft::change(state.kind("mine").expect("the owner's"));
        assert_eq!(draft.call(), Ok(None));
        draft.rule = String::new();
        let changed = Call::Change {
            id: "mine".into(),
            name: None,
            shape: None,
            rule: Some(String::new()),
        };
        assert_eq!(draft.call(), Ok(Some(changed)));
    }
}
