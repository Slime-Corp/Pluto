//! The memories as Markdown, a file for each subject and each chat project, to be taken elsewhere.

use super::{Entry, State};

/// The name of the folder that holds the files.
pub const FOLDER: &str = "Pluto memory";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    /// No other file has it, whatever the case of the letters.
    pub name: String,
    pub text: String,
}

/// `title` is that of a project still there.
pub fn files(state: &State, title: impl Fn(&str) -> Option<String>) -> Vec<File> {
    let mut parts = state.subjects();
    let mut projects: Vec<&str> = Vec::new();
    for entry in &state.entries {
        if let Some(project) = entry.project.as_deref()
            && !projects.contains(&project)
        {
            projects.push(project);
        }
    }
    parts.extend(projects.into_iter().map(|project| {
        let title = title(project).unwrap_or_else(|| "one that is gone".to_owned());
        (
            format!("Project {title}"),
            state.of(Some(project)).collect(),
        )
    }));
    let mut files: Vec<File> = Vec::new();
    for (title, entries) in parts {
        let base = file_name(&title);
        let is_free = |name: &str| {
            let name = name.to_lowercase();
            files.iter().all(|file| file.name.to_lowercase() != name)
        };
        let numbered = (2..).map(|n| format!("{base} {n}.md"));
        let mut names = std::iter::once(format!("{base}.md")).chain(numbered);
        let name = names.find(|name| is_free(name)).unwrap_or_default();
        files.push(File {
            name,
            text: markdown(&title, &entries),
        });
    }
    files
}

/// The oldest first, as they were said.
fn markdown(title: &str, entries: &[&Entry]) -> String {
    let mut text = format!("# {title}\n\n");
    for entry in entries.iter().rev() {
        text += &format!("- {}\n", entry.text.replace('\n', "\n  "));
    }
    text
}

/// A name that Linux, Android and Windows take.
fn file_name(title: &str) -> String {
    let refused = |c: char| c.is_control() || "/\\:*?\"<>|".contains(c);
    let name = title.replace(refused, " ");
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let name: String = name.chars().take(60).collect();
    let name = name.trim_matches(['.', ' ']);
    if name.is_empty() { "Memory" } else { name }.to_owned()
}
