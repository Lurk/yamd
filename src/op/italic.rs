use crate::{
    lexer::{Token, TokenKind},
    op::{Node, Parser, delimited::delimited},
};

fn is_underscore(t: &Token) -> bool {
    t.kind == TokenKind::Underscore && t.range.len() == 1
}

pub fn italic(p: &mut Parser) -> bool {
    delimited(p, Node::Italic, is_underscore)
}

#[cfg(test)]
mod tests {
    use crate::op::{Node, Op, Parser, italic::italic};

    #[test]
    fn happy_path() {
        let mut p: Parser = "_happy_".into();
        assert!(italic(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Italic, p.span(0..1)),
                Op::new_value(p.span(1..2)),
                Op::new_end(Node::Italic, p.span(2..3))
            ]
        );
    }
}
