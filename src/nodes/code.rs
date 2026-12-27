use std::fmt::Display;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// # Code
///
/// Fenced code block.
///
/// The opening fence is a [Backtick](type@crate::lexer::TokenKind::Backtick) of length 3 at the
/// start of a line. An optional [lang](Code::lang) and an [EOL](type@crate::lexer::TokenKind::Eol)
/// follow it. The closing fence is a [Backtick](type@crate::lexer::TokenKind::Backtick) of length 3
/// at the start of a line, with nothing after it on its line. A fence with more text on its line is
/// part of the code.
///
/// YAMD does not parse the [code](Code::code). The [lang](Code::lang) tells applications and
/// editors how to read the code.
///
/// Example without lang:
///
/// ~~~text
/// ```
/// plain text
/// ```
/// ~~~
///
/// Example with lang:
///
/// ~~~text
/// ```rust
/// let a = 42;
/// ```
/// ~~~
///
/// HTML equivalent:
///
/// ```html
/// <pre><code class="rust">let a = 42;</code></pre>
/// ```
#[derive(Debug, PartialEq, Clone, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Code {
    /// The language of the code.
    pub lang: Option<String>,
    /// The text between the opening fence line and the closing fence line. The line end after the
    /// opening fence and the line end before the closing fence are part of the fences.
    pub code: String,
}

impl Code {
    /// An empty `lang` becomes `None`.
    pub fn new(lang: Option<String>, code: impl Into<String>) -> Self {
        Self {
            lang: lang.filter(|l| !l.is_empty()),
            code: code.into(),
        }
    }
}

impl Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "```{}\n{}\n```",
            self.lang
                .as_deref()
                .unwrap_or_default()
                .replace("\\", "\\\\")
                .replace("`", "\\`")
                .replace("\n", "\\\n"),
            self.code.replace("\\", "\\\\").replace("```", "\\```")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code() {
        let code = Code::new(Some("rust".into()), "let a = 42;");
        assert_eq!(code.to_string(), "```rust\nlet a = 42;\n```");
    }

    #[test]
    fn code_with_backtick() {
        let code = Code::new(Some("rust".into()), "let a = 42;\nlet ```b` = 43;");
        assert_eq!(
            code.to_string(),
            "```rust\nlet a = 42;\nlet \\```b` = 43;\n```"
        );
    }

    #[test]
    fn language_with_eol() {
        let code = Code::new(Some("rust\n\n".into()), "let a = 42;");
        assert_eq!(code.to_string(), "```rust\\\n\\\n\nlet a = 42;\n```");
    }

    #[test]
    fn without_lang() {
        assert_eq!(Code::new(None, "x").to_string(), "```\nx\n```");
    }

    #[test]
    fn new_keeps_lang_as_written_and_empty_lang_is_none() {
        assert_eq!(
            Code::new(Some(" rust ".into()), "x").lang.as_deref(),
            Some(" rust ")
        );
        assert_eq!(Code::new(Some("".into()), "x").lang, None);
    }
}
