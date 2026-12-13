use crate::{
    lexer::{Token, TokenKind},
    op::{Node, Parser, delimited::delimited},
};

fn is_tilde(t: &Token) -> bool {
    t.kind == TokenKind::Tilde && t.range.len() == 2
}

pub fn strikethrough(p: &mut Parser) -> bool {
    delimited(p, Node::Strikethrough, is_tilde)
}

#[cfg(test)]
mod tests {
    use crate::op::{Node, Op, Parser, strikethrough::strikethrough};

    #[test]
    fn happy_path() {
        let mut p: Parser = "~~happy~~".into();
        assert!(strikethrough(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Strikethrough, p.span(0..1)),
                Op::new_value(p.span(1..2)),
                Op::new_end(Node::Strikethrough, p.span(2..3)),
            ]
        );
    }
}
