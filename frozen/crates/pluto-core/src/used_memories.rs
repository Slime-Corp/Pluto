//! The memories that a chat's answer says it rests on.
//!
//! The server asks the agent (`memoryText.ts` in `pluto-server`) to end such an answer with
//! `[pluto-memories]: # (id id)`, a line that Markdown does not draw: the definition of a link that
//! nothing uses. It is taken out wherever an answer is read, copied or saved
//! ([`crate::model::TurnItem::text`]), and read here alone.

/// How the line begins (`USED_MARK`).
const MARK: &str = "[pluto-memories]: #";
/// The most that is read of a line: an agent is told of far fewer.
const MAX: usize = 50;

/// `answer` without that line. While it is `streaming`, without the start of one either: it would
/// show until its end came.
pub fn without(answer: &str, streaming: bool) -> &str {
    let mut kept = answer;
    loop {
        let trimmed = kept.trim_end();
        let start = trimmed.rfind('\n').map_or(0, |line| line + 1);
        let line = trimmed[start..].trim_start();
        let begins = streaming && !line.is_empty() && MARK.starts_with(line);
        if !(line.starts_with(MARK) || begins && kept.len() == answer.len()) {
            // As it came, but for the space that stood before the line.
            return if kept.len() == answer.len() {
                answer
            } else {
                trimmed
            };
        }
        kept = &trimmed[..start];
    }
}

/// The ids that the line names, each once, in its order. The server gives a memory's id with its
/// version, `id.version`; an agent may forget the version.
pub fn named(answer: &str) -> Vec<&str> {
    let mut ids = Vec::new();
    let lines = answer
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix(MARK));
    for word in lines.flat_map(|line| line.split([' ', '\t', ',', '(', ')'])) {
        let id = match word.rsplit_once('.') {
            Some((id, version)) if version.parse::<u64>().is_ok() => id,
            _ => word,
        };
        if !id.is_empty() && !ids.contains(&id) && ids.len() < MAX {
            ids.push(id);
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANSWER: &str = "You live in Lyon.\n\n[pluto-memories]: # (a1.2 b2.13)";

    #[test]
    fn a_line_set_back_is_one_too() {
        let answer = "Yes.\n\n  [pluto-memories]: # (a1.2)";
        assert_eq!(without(answer, false), "Yes.");
        assert_eq!(named(answer), ["a1"]);
    }

    #[test]
    fn the_line_is_taken_out_and_the_answer_left_as_it_came() {
        assert_eq!(without(ANSWER, false), "You live in Lyon.");
        assert_eq!(
            without(&format!("{ANSWER}\n \n"), false),
            "You live in Lyon."
        );
        let twice = format!("{ANSWER}\n[pluto-memories]: # (c)");
        assert_eq!(without(&twice, false), "You live in Lyon.");
        assert_eq!(without("[pluto-memories]: # (a)", false), "");
        for text in [
            "",
            "\n",
            "Said.\n\n",
            "[a]: # (b)",
            "See `[pluto-memories]: # (a)`",
        ] {
            assert_eq!(without(text, false), text);
        }
    }

    #[test]
    fn it_does_not_show_while_it_is_written() {
        for end in ANSWER.find('[').unwrap()..=ANSWER.len() {
            let shown = without(&ANSWER[..end], true);
            assert_eq!(shown.trim_end(), "You live in Lyon.", "at {end}");
        }
        // Whole, an answer may end so.
        assert_eq!(without("Then:\n[", false), "Then:\n[");
        assert_eq!(without("Then:\n[x", true), "Then:\n[x");
        assert_eq!(without("Then: [", true), "Then: [");
    }

    #[test]
    fn it_names_each_memory_once() {
        assert_eq!(named(ANSWER), ["a1", "b2"]);
        let loose = "x\n[pluto-memories]: # (a1, a1.3  c.d)\n";
        assert_eq!(named(loose), ["a1", "c.d"]);
        assert!(named("No memory.").is_empty());
        assert!(named("[pluto-memories]: # ()").is_empty());
        let many = (0..900).map(|id| format!("m{id} ")).collect::<String>();
        assert_eq!(named(&format!("{MARK} ({many})")).len(), MAX);
    }
}
