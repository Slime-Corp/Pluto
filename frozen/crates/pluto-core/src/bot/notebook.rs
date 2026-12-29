//! The Bot's notebook: what it noted for its next days, a file on the server's computer that the
//! owner reads and corrects. The Bot may write in it while the owner does: a correction names the
//! text that it replaces, and the server refuses it when that has changed.

use serde_json::{Value, json};

use super::Call;

/// The longest notebook, in characters as the server counts them (UTF-16).
pub const LONGEST: usize = 8_000;

/// `BotNotebook`: the file as it was when it was read.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Notebook {
    pub text: String,
    /// Of this text, for the server to tell whether it is still the same.
    version: String,
    /// Where the file is, on the server's computer.
    pub path: String,
}

impl Notebook {
    pub fn read(value: &Value) -> Option<Self> {
        let words = |key: &str| value[key].as_str().map(str::to_owned);
        Some(Self {
            text: words("text")?,
            version: words("version")?,
            path: crate::forge::one_line(&words("path").unwrap_or_default()),
        })
    }

    /// Puts `text` in place of this one.
    pub fn corrected(&self, text: &str) -> Call {
        Call::WriteNotebook {
            text: text.to_owned(),
            version: self.version.clone(),
        }
    }

    pub(super) fn written(text: &str, version: &str) -> Value {
        json!({"text": text, "version": version})
    }
}

/// "120 of 8,000 characters", and whether that is too many.
pub fn length(text: &str) -> (String, bool) {
    let count = text.encode_utf16().count();
    let said = |count: usize| match count {
        0..1_000 => count.to_string(),
        _ => format!("{},{:03}", count / 1_000, count % 1_000),
    };
    let words = format!("{} of {} characters", said(count), said(LONGEST));
    (words, count > LONGEST)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_correction_names_the_text_that_it_replaces() {
        let book = json!({"text": "Tea\n", "version": "v1", "path": "/srv/bot/notebook.md"});
        let book = Notebook::read(&book).expect("a notebook");
        assert_eq!(book.text, "Tea\n");
        let call = book.corrected("Coffee\n");
        assert_eq!(call.method(), "bot.writeNotebook");
        assert_eq!(call.payload(), json!({"text": "Coffee\n", "version": "v1"}));
        assert_eq!(Call::Notebook.method(), "bot.notebook");
        assert_eq!(Call::Notebook.payload(), json!({}));
        for value in [json!(null), json!({"text": "Tea"}), json!({"version": "v"})] {
            assert_eq!(Notebook::read(&value), None, "{value}");
        }
    }

    #[test]
    fn its_length_is_the_servers() {
        assert_eq!(length("Tea"), ("3 of 8,000 characters".into(), false));
        assert!(!length(&"a".repeat(8_000)).1);
        assert_eq!(
            length(&"\u{1F600}".repeat(4_001)),
            ("8,002 of 8,000 characters".into(), true)
        );
    }
}
