use crate::{
    lexer::Token,
    op::{Node, Op, Parser},
};

/// Parses a delimited inline node: an opening delimiter, the content, and a closing delimiter.
/// Both delimiters match `is_delimiter`. YAMD does not parse the content.
pub fn delimited(p: &mut Parser, node: Node, is_delimiter: impl Fn(&Token) -> bool + Copy) -> bool {
    let start = p.pos;
    let Some(start_range) = p.eat(is_delimiter) else {
        return false;
    };
    let Some((body_range, end_range)) = p.eat_until(is_delimiter) else {
        p.pos = start;
        return false;
    };
    let start_content = p.span(start_range);
    let body_content = p.span(body_range);
    let end_content = p.span(end_range);
    p.ops.push(Op::new_start(node, start_content));
    p.ops.push(Op::new_value(body_content));
    p.ops.push(Op::new_end(node, end_content));
    true
}

#[cfg(test)]
mod tests {
    use crate::{
        lexer::{Token, TokenKind},
        op::{Node, Op, Parser, delimited::delimited, parser::StopCondition},
    };

    fn is_star(t: &Token) -> bool {
        t.kind == TokenKind::Star && t.range.len() == 1
    }

    #[test]
    fn happy_path() {
        let mut p: Parser = "*happy*".into();
        assert!(delimited(&mut p, Node::Emphasis, is_star));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Emphasis, p.span(0..1)),
                Op::new_value(p.span(1..2)),
                Op::new_end(Node::Emphasis, p.span(2..3)),
            ]
        );
    }

    #[test]
    fn no_closing_token() {
        let mut p: Parser = "*happy".into();
        assert!(!delimited(&mut p, Node::Emphasis, is_star));
        assert!(p.ops.is_empty());
        assert_eq!(
            p.peek(),
            Some((0, &Token::new(TokenKind::Star, 0..1, true)))
        )
    }

    #[test]
    fn blank_line() {
        let mut p: Parser = "*ha\n\nppy*".into();
        p.with_eof(StopCondition::BlankLine, |p| {
            assert!(!delimited(p, Node::Emphasis, is_star));
            assert!(p.ops.is_empty());
            assert_eq!(
                p.peek(),
                Some((0, &Token::new(TokenKind::Star, 0..1, true)))
            );
        });
    }

    #[test]
    fn other_length_delimiter_is_content() {
        let mut p: Parser = "*a**b*".into();
        assert!(delimited(&mut p, Node::Emphasis, is_star));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Emphasis, p.span(0..1)),
                Op::new_value(p.span(1..4)),
                Op::new_end(Node::Emphasis, p.span(4..5)),
            ]
        );
    }
}
