use crate::{
    lexer::{Token, TokenKind},
    op::{Node, Parser, fenced::fenced},
};

fn is_backtick3(t: &Token) -> bool {
    t.kind == TokenKind::Backtick && t.is_line_start && t.range.len() == 3
}

pub fn code(p: &mut Parser) -> bool {
    fenced(p, Node::Code, is_backtick3)
}

#[cfg(test)]
mod tests {
    use crate::{
        lexer::{Token, TokenKind},
        op::{Content, Node, Op, OpKind, Parser, code::code, parser::StopCondition},
    };

    #[test]
    fn happy_path() {
        let mut p: Parser = "```rust\nprintln!(\"hello\");\n```".into();
        assert!(code(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Code, p.span(0..1)),
                Op::new_start(Node::Modifier, p.span(0..0)),
                Op::new_value(p.span(1..2)),
                Op::new_end(Node::Modifier, p.span(2..3)),
                Op::new_value(Content::span(8..26)),
                Op::new_end(Node::Code, Content::span(26..30)),
            ]
        );
    }

    #[test]
    fn eol_before_lang() {
        let mut p: Parser = "```\nprintln!(\"hello\");\n```".into();
        assert!(code(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Code, p.span(0..2)),
                Op::new_value(Content::span(4..22)),
                Op::new_end(Node::Code, Content::span(22..26)),
            ]
        );
    }

    #[test]
    fn opening_line_followed_by_blank_line_has_no_modifier() {
        let mut p: Parser = "```\n\nx\n```".into();
        assert!(code(&mut p));
        assert!(
            p.ops
                .iter()
                .all(|op| op.kind != OpKind::Start(Node::Modifier)),
            "{:?}",
            p.ops
        );
    }

    #[test]
    fn outer_stops_do_not_interrupt_fence_scan() {
        let mut p: Parser = "```\nbody\n%}\n```".into();
        p.with_eof(StopCondition::CollapsibleEnd, |p| {
            assert!(code(p));
        });
        assert!(p.at_eof());
    }

    #[test]
    fn do_not_have_closing_token() {
        let mut p: Parser = "```\nprintln!(\"hello\");\n``".into();
        assert!(!code(&mut p));
        assert!(p.ops.is_empty());
        assert_eq!(
            p.peek(),
            Some((0, &Token::new(TokenKind::Backtick, 0..3, true),))
        );
    }

    #[test]
    fn trailing_eol_consumed() {
        let mut p: Parser = "```\ncode\n```\n".into();
        assert!(code(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Code, p.span(0..2)),
                Op::new_value(Content::span(4..8)),
                Op::new_end(Node::Code, Content::span(8..13)),
            ]
        );
        assert!(p.at_eof());
    }

    #[test]
    fn closing_backticks_not_at_block_boundary() {
        let mut p: Parser = "```\ncode\n```extra".into();
        assert!(!code(&mut p));
        assert!(p.ops.is_empty());
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn terminator_in_the_middle_and_do_not_have_closing_token() {
        let mut p: Parser = "```\nprintln!(\"hello\");\n\n\n``".into();
        assert!(!code(&mut p));
        assert!(p.ops.is_empty());
        assert_eq!(
            p.peek(),
            Some((0, &Token::new(TokenKind::Backtick, 0..3, true),))
        );
    }
}
