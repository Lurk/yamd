use crate::{
    lexer::{Token, TokenKind},
    op::{Node, Parser, delimited::delimited},
};

fn is_star(t: &Token) -> bool {
    t.kind == TokenKind::Star && t.range.len() == 1
}

pub fn emphasis(p: &mut Parser) -> bool {
    delimited(p, Node::Emphasis, is_star)
}

#[cfg(test)]
mod tests {
    use crate::op::{Node, Op, Parser, emphasis::emphasis};

    #[test]
    fn happy_path() {
        let mut p: Parser = "*happy*".into();
        assert!(emphasis(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Emphasis, p.span(0..1)),
                Op::new_value(p.span(1..2)),
                Op::new_end(Node::Emphasis, p.span(2..3)),
            ]
        );
    }
}
