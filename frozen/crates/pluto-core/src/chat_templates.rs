//! The few ways to begin that an empty chat offers: each puts words in the composer, which the owner
//! completes and sends. Nothing is sent for them, and nothing hidden goes with it.

/// A way to begin a chat.
#[derive(Debug, PartialEq, Eq)]
pub struct Template {
    pub name: &'static str,
    pub icon: &'static str,
    /// Ends where the owner goes on writing.
    pub text: &'static str,
}

pub const TEMPLATES: [Template; 4] = [
    Template {
        name: "Learn step by step",
        icon: "graduation-cap",
        text: "Teach me the subject below step by step. First ask what I know already and what I \
               want to be able to do. Then go one short step at a time: explain it with an example, \
               ask me one question, and wait for my answer before going on. When I am wrong, give \
               me a hint before the answer. Subject: ",
    },
    Template {
        name: "Summarize",
        icon: "list",
        text: "Summarize what follows: the main point in one sentence, then the points that matter, \
               then what is left open. Say so if something in it looks wrong. Text: ",
    },
    Template {
        name: "Compare",
        icon: "scale",
        text: "Compare the options below in a table, on what matters for a choice, then say which \
               one you would take and what would change your mind. Options: ",
    },
    Template {
        name: "Improve my text",
        icon: "pencil",
        text: "Correct the text below and make it clearer, in its own language and in my voice. Give \
               the new text first, then the changes that matter in a short list. Text: ",
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_template_leaves_the_owner_at_the_place_to_write() {
        for template in &TEMPLATES {
            assert!(template.text.ends_with(": "), "{}", template.name);
            assert!(!template.text.contains('\n') && !template.text.contains("  "));
        }
    }
}
