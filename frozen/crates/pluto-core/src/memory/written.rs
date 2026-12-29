//! What the owner writes in a form until the server took it: a memory, its correction, or a change
//! said in a sentence. Nothing typed is lost, and nothing written meanwhile is replaced unseen.

use super::brought;
use super::{Addition, Call, State};

/// While the server is not heard.
pub const AWAY: &str = "The server does not answer for now. Try again once it does.";

#[derive(Clone, Debug, PartialEq)]
pub enum Writes {
    /// A memory of the owner's, or of a chat project. Its id stays while it is tried again, so that
    /// it is added once.
    New { id: String, project: Option<String> },
    /// The memory of this id, as it was at that version.
    Correction { id: String, version: u64 },
    /// "I moved to Lyon".
    Sentence,
}

impl Writes {
    pub fn new(project: Option<String>) -> Self {
        let Addition { id, .. } = Addition::new("");
        Self::New { id, project }
    }

    /// What to ask for `text`, or why it cannot be asked. `refusal`: why the last try was refused, as
    /// the form says it. The text replaces what the owner read there, and nothing later that they never saw.
    pub fn call(&self, state: &State, text: &str, refusal: Option<&str>) -> Result<Call, String> {
        let text = text.trim();
        if text.is_empty() {
            return Err("Write something first.".into());
        }
        Ok(match self {
            Self::New { id, project } => {
                let (id, text) = (id.clone(), text.to_owned());
                Call::add(project.as_deref(), Addition { id, text })
            }
            Self::Correction { id, version } => {
                let entry = state.entry(id);
                let entry = entry.ok_or("It was forgotten meanwhile. Copy your text first.")?;
                let now = entry.shown();
                let was_read =
                    refusal.is_some_and(|why| why.contains(&now) || why.contains(&entry.text));
                if entry.version != *version && !was_read {
                    return Err(format!(
                        "It changed meanwhile: \u{201c}{now}\u{201d}. Save again to replace it."
                    ));
                }
                entry.edit(text)
            }
            Self::Sentence => Call::Say {
                sentence: text.to_owned(),
            },
        })
    }
}

/// A line of what another assistant said, kept or refused.
#[derive(Clone, Debug, PartialEq)]
pub struct Brought {
    pub new: Addition,
    pub kept: bool,
}

impl Brought {
    /// The lines of `answer`, all kept to begin with; why not, when it holds none.
    pub fn read(answer: &str) -> Result<Vec<Self>, String> {
        let lines: Vec<_> = brought::lines(answer)
            .iter()
            .map(|line| Self {
                new: Addition::new(line),
                kept: true,
            })
            .collect();
        if lines.is_empty() {
            return Err("Nothing in it tells something of you.".into());
        }
        Ok(lines)
    }

    /// Adds the lines that were not refused; `None` when all were.
    pub fn keep(lines: &[Self]) -> Option<Call> {
        let kept = lines.iter().filter(|line| line.kept);
        let entries: Vec<_> = kept.map(|line| line.new.clone()).collect();
        (!entries.is_empty()).then_some(Call::Add {
            project: None,
            entries,
            imported: true,
        })
    }
}
