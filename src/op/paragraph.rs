use crate::op::{
    Content, Node, Op, anchor::anchor, bold::bold, code_span::code_span, emphasis::emphasis,
    italic::italic, parser::Parser, strikethrough::strikethrough,
};

pub fn paragraph(p: &mut Parser) {
    p.ops.push(Op::new_start(Node::Paragraph, Content::empty()));
    let mut text_start: Option<usize> = None;
    while !p.at_eof() {
        let pos = p.pos;
        let snap = p.ops.len();
        let matched =
            strikethrough(p) || italic(p) || bold(p) || anchor(p) || code_span(p) || emphasis(p);
        if matched {
            if let Some(start) = text_start.take() {
                let content = p.span(start..pos);
                p.ops.insert(snap, Op::new_value(content));
            }
        } else {
            text_start.get_or_insert(p.pos);
            p.next();
        }
    }

    if let Some(start) = text_start {
        let content = p.span(start..p.pos);
        p.ops.push(Op::new_value(content));
    }
    p.ops.push(Op::new_end(Node::Paragraph, Content::empty()));
}

#[cfg(test)]
mod tests {
    use crate::{
        lexer::TokenKind,
        op::{
            Content, Node, Op, OpKind,
            paragraph::paragraph,
            parser::{Parser, StopCondition},
        },
    };

    #[test]
    fn happy_path() {
        let mut p: Parser = "hello **world** _foo_ ~~bar~~ `code` *em* [a](u)".into();

        paragraph(&mut p);

        assert_eq!(p.ops.first().unwrap().kind, OpKind::Start(Node::Paragraph));
        assert_eq!(p.ops.last().unwrap().kind, OpKind::End(Node::Paragraph));
        assert!(p.ops.len() > 2);
    }

    #[test]
    fn stops_before_blank_line() {
        let mut p: Parser = "hello\n\nworld".into();
        p.with_eof(StopCondition::BlankLine, |p| {
            paragraph(p);
            assert_eq!(p.ops.first().unwrap().kind, OpKind::Start(Node::Paragraph));
            assert_eq!(p.ops.last().unwrap().kind, OpKind::End(Node::Paragraph));
            let (_, token) = p.peek().unwrap();
            assert_eq!(token.kind, TokenKind::Eol);
            assert!(!token.is_line_start);
        });
    }

    #[test]
    fn text_only() {
        let input = "hello world";
        let mut p: Parser = input.into();
        paragraph(&mut p);
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(Content::span(0..input.len())),
                Op::new_end(Node::Paragraph, Content::empty()),
            ]
        );
    }
}
