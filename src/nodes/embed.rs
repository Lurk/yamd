use std::fmt::Display;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

/// # Embed
///
/// Starts with [LeftCurlyBrace](type@crate::lexer::TokenKind::LeftCurlyBrace) of length 2.
///
/// The [kind](Embed::kind) is every token before the [pipe](type@crate::lexer::TokenKind::Pipe).
///
/// The [args](Embed::args) are every token before the
/// [RightCurlyBrace](type@crate::lexer::TokenKind::RightCurlyBrace) of length 2.
///
/// The kind and the args cannot contain a blank line. If a blank line occurs before the closing
/// `}}`, the text is not an embed.
///
/// Examples:
///
/// ```text
/// {{youtube|dQw4w9WgXcQ}}
/// ```
///
/// HTML equivalent:
///
/// ```html
/// <iframe class="youtube" src="https://www.youtube.com/embed/dQw4w9WgXcQ"></iframe>
/// ```
#[derive(Debug, PartialEq, Clone, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Embed {
    pub kind: String,
    pub args: String,
}

impl Embed {
    pub fn new<K: Into<String>, A: Into<String>>(kind: K, args: A) -> Self {
        Self {
            kind: kind.into(),
            args: args.into(),
        }
    }
}

impl Display for Embed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{{{{{}|{}}}}}",
            self.kind
                .replace("\\", "\\\\")
                .replace("{", "\\{")
                .replace("|", "\\|"),
            self.args
                .replace("\\", "\\\\")
                .replace("{", "\\{")
                .replace("%", "\\%")
                .replace("}", "\\}")
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embed() {
        let embed = Embed::new("youtube", "dQw4w9WgXcQ");
        assert_eq!(embed.to_string(), "{{youtube|dQw4w9WgXcQ}}");
    }

    #[test]
    fn embed_with_escaped_parts() {
        let embed = Embed::new("youtube|as", "dQw4w9WgXcQ}}");
        assert_eq!(embed.to_string(), "{{youtube\\|as|dQw4w9WgXcQ\\}\\}}}");
    }
}
