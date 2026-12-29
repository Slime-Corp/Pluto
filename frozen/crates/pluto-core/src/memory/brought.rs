//! What another assistant knows of the owner, pasted: the question to ask it, and its answer cut
//! into lines that are kept or refused one by one.

/// What to ask the other assistant.
pub const QUESTION: &str = "Export all of my stored memories and any context you've learned about \
    me from past conversations. Preserve my words verbatim where possible, especially for \
    instructions and preferences.";

/// The longest memory that the server takes, in UTF-16 units, as it counts them.
pub const LONGEST: usize = 1000;

/// The memories of `answer`, each once, in its order. Titles, fences and the sentences that announce
/// a list are left out.
pub fn lines(answer: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in answer.lines().filter_map(memory) {
        for part in cut(line) {
            if !lines.contains(&part) {
                lines.push(part);
            }
        }
    }
    lines
}

/// What `line` says, without the marks of its list; `None` when it says nothing of the owner.
fn memory(line: &str) -> Option<&str> {
    let line = line.trim();
    let is_rule = line
        .chars()
        .all(|c| matches!(c, '-' | '=' | '_' | '*' | ' '));
    if is_rule || line.starts_with(['#', '`', '~']) || line.ends_with([':', '\u{ff1a}']) {
        return None;
    }
    let line = undated(unmarked(line));
    // "**Work**" alone is a title.
    let bold = line.strip_prefix("**").and_then(|l| l.strip_suffix("**"));
    if bold.is_some_and(|title| !title.contains("**")) || line.ends_with(":**") {
        return None;
    }
    (!line.is_empty()).then_some(line)
}

/// `line` without its bullet or its number.
fn unmarked(line: &str) -> &str {
    if let Some(rest) = line.strip_prefix(['-', '*', '+', '\u{2022}', '\u{2013}', '>'])
        && rest.starts_with(char::is_whitespace)
    {
        return unmarked(rest.trim_start());
    }
    let digits = line.trim_start_matches(|c: char| c.is_ascii_digit());
    let is_number = (1..=3).contains(&(line.len() - digits.len()));
    match digits.strip_prefix(['.', ')']) {
        Some(rest) if is_number && rest.starts_with(char::is_whitespace) => rest.trim_start(),
        _ => line,
    }
}

/// `line` without the date that an assistant writes first: "[2026-03-01] - ".
fn undated(line: &str) -> &str {
    let Some((date, rest)) = line.strip_prefix('[').and_then(|l| l.split_once(']')) else {
        return line;
    };
    let words = ["unknown", "no date", "date unknown"];
    let is_date = date.starts_with(|c: char| c.is_ascii_digit())
        && date
            .chars()
            .all(|c| c.is_ascii_digit() || "-/.: TZ".contains(c));
    if !is_date && !words.contains(&date.to_lowercase().as_str()) {
        return line;
    }
    rest.trim_start_matches([' ', '-', '\u{2013}', '\u{2014}', ':'])
}

/// Where to cut `text` at the latest for the server to take it; `None` when it takes it whole.
fn too_long(text: &str) -> Option<usize> {
    let mut length = 0;
    text.char_indices().find_map(|(at, c)| {
        length += c.len_utf16();
        (length > LONGEST).then_some(at)
    })
}

/// `line` in parts that the server takes, cut after a sentence, else after a word.
fn cut(line: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut rest = line;
    while let Some(end) = too_long(rest) {
        let room = &rest[..end];
        let sentence = room.rfind(". ").map(|at| at + 1);
        let at = sentence.or_else(|| room.rfind(' ')).filter(|at| *at > 0);
        let (part, after) = rest.split_at(at.unwrap_or(end));
        parts.push(part.trim().to_owned());
        rest = after.trim();
    }
    parts.push(rest.to_owned());
    parts.retain(|part| !part.is_empty());
    parts
}
