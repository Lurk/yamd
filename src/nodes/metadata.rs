use std::fmt::Display;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// # Metadata
///
/// Optional frontmatter. It can only be at the start of the document.
///
/// The opening fence is a [Minus](type@crate::lexer::TokenKind::Minus) of length 3. An optional
/// [lang](Metadata::lang) and an [EOL](type@crate::lexer::TokenKind::Eol) follow it. The closing
/// fence is a [Minus](type@crate::lexer::TokenKind::Minus) of length 3 at the start of a line, with
/// nothing after it on its line. A fence with more text on its line is part of the body.
///
/// YAMD does not parse the [body](Metadata::body). The [lang](Metadata::lang) tells applications
/// and editors how to read the body.
///
/// Example without lang:
///
/// ```text
/// ---
/// title: "Yamd"
/// tags:
/// - software
/// - rust
/// ---
/// ```
///
/// Example with lang:
///
/// ```text
/// ---toml
/// title = "Yamd"
/// tags = ["software", "rust"]
/// ---
/// ```
#[derive(Debug, PartialEq, Eq, Clone, Default)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Metadata {
    /// The language of the body.
    pub lang: Option<String>,
    /// The text between the opening fence line and the closing fence line. The line end after the
    /// opening fence and the line end before the closing fence are part of the fences.
    pub body: String,
}

impl Metadata {
    /// An empty `lang` becomes `None`.
    pub fn new(lang: Option<String>, body: impl Into<String>) -> Self {
        let lang = lang.filter(|l| !l.is_empty());
        Self {
            lang,
            body: body.into(),
        }
    }
}

impl Display for Metadata {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("---")?;
        if let Some(lang) = &self.lang {
            // If the language starts with `-`, the lexer joins it to the fence. The result is a
            // longer Minus token, and that token does not open metadata.
            if lang.starts_with('-') {
                f.write_str("\\")?;
            }
            f.write_str(&lang.replace('\\', "\\\\").replace('\n', "\\\n"))?;
        }
        write!(f, "\n{}\n---", self.body)
    }
}

#[cfg(test)]
mod tests {
    use super::Metadata;

    #[test]
    fn display_untagged() {
        assert_eq!(Metadata::new(None, "a: 1").to_string(), "---\na: 1\n---");
    }

    #[test]
    fn display_tagged() {
        assert_eq!(
            Metadata::new(Some("toml".into()), "a = 1").to_string(),
            "---toml\na = 1\n---"
        );
    }

    #[test]
    fn display_escapes_leading_dash_in_lang() {
        assert_eq!(
            Metadata::new(Some("-x".into()), "a").to_string(),
            "---\\-x\na\n---"
        );
    }

    #[test]
    fn display_escapes_backslash_in_lang() {
        assert_eq!(
            Metadata::new(Some("a\\b".into()), "x").to_string(),
            "---a\\\\b\nx\n---"
        );
    }

    #[test]
    fn new_keeps_lang_and_body_as_written() {
        assert_eq!(
            Metadata::new(Some("  toml ".into()), "\r\na\r\n"),
            Metadata {
                lang: Some("  toml ".into()),
                body: "\r\na\r\n".into()
            }
        );
        assert_eq!(Metadata::new(Some("".into()), "a").lang, None);
    }
}
