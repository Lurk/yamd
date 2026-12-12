use crate::op::{Content, Node, Op, Parser, parser::eol_or_terminator};

pub fn modifier(p: &mut Parser) -> bool {
    if p.peek().is_some_and(|(_, t)| t.is_line_start) {
        return false;
    }

    let Some((body_range, end_range)) = p.eat_until(eol_or_terminator) else {
        return false;
    };

    let body_content = p.span(body_range);
    let end_content = p.span(end_range);
    p.ops.push(Op::new_start(Node::Modifier, Content::empty()));
    p.ops.push(Op::new_value(body_content));
    p.ops.push(Op::new_end(Node::Modifier, end_content));
    true
}
