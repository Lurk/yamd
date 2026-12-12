use crate::{
    lexer::{Token, TokenKind},
    op::{Node, Parser, fenced::fenced},
};

fn is_three_dashes(t: &Token) -> bool {
    t.kind == TokenKind::Minus && t.is_line_start && t.range.len() == 3
}

pub fn metadata(p: &mut Parser) -> bool {
    fenced(p, Node::Metadata, is_three_dashes)
}

#[cfg(test)]
mod tests {
    use crate::{
        lexer::{Token, TokenKind},
        op::{Content, Node, Op, OpKind, metadata::metadata},
    };

    #[test]
    fn tagged() {
        let input = "---toml\nk\n---";
        let mut p = input.into();
        assert!(metadata(&mut p));
        let kinds: Vec<&OpKind> = p.ops.iter().map(|o| &o.kind).collect();
        assert_eq!(
            kinds,
            vec![
                &OpKind::Start(Node::Metadata),
                &OpKind::Start(Node::Modifier),
                &OpKind::Value,
                &OpKind::End(Node::Modifier),
                &OpKind::Value,
                &OpKind::End(Node::Metadata),
            ]
        );
        assert_eq!(p.ops[2].content.as_str(input), "toml");
    }

    #[test]
    fn happy_path() {
        let mut p = "---\ncontent\n---".into();
        assert!(metadata(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Metadata, Content::span(0..4)),
                Op::new_value(Content::span(4..11)),
                Op::new_end(Node::Metadata, Content::span(11..15)),
            ]
        );
    }

    #[test]
    fn no_closing_delimiter() {
        let mut p = "---\ncontent".into();
        assert!(!metadata(&mut p));
        assert!(p.ops.is_empty());
        assert_eq!(
            p.peek(),
            Some((0, &Token::new(TokenKind::Minus, 0..3, true)))
        );
    }

    #[test]
    fn no_content() {
        let mut p = "---\n---".into();
        assert!(metadata(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Metadata, Content::span(0..4)),
                Op::new_value(Content::span(4..4)),
                Op::new_end(Node::Metadata, Content::span(4..7)),
            ],
        );
    }

    #[test]
    fn only_opening_token() {
        let mut p = "---".into();
        assert!(!metadata(&mut p));
        assert!(p.ops.is_empty());
        assert_eq!(
            p.peek(),
            Some((0, &Token::new(TokenKind::Minus, 0..3, true)))
        );
    }
}
