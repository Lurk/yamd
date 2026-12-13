use crate::{
    lexer::{Token, TokenKind},
    op::{Node, Parser, delimited::delimited},
};

fn is_backtick(t: &Token) -> bool {
    t.kind == TokenKind::Backtick && t.range.len() == 1
}

pub fn code_span(p: &mut Parser) -> bool {
    delimited(p, Node::CodeSpan, is_backtick)
}

#[cfg(test)]
mod tests {
    use crate::op::{Node, Op, Parser, code_span::code_span};

    #[test]
    fn happy_path() {
        let mut p: Parser = "`happy path`".into();
        assert!(code_span(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::CodeSpan, p.span(0..1)),
                Op::new_value(p.span(1..2)),
                Op::new_end(Node::CodeSpan, p.span(2..3)),
            ]
        );
    }
}
