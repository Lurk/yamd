use crate::{
    lexer::Token,
    op::{
        Node, Op, Parser,
        modifier::modifier,
        parser::{eol, eol_or_terminator},
    },
};

/// Parses a fenced block: an opening fence, an optional modifier to the line end, the body, and a
/// closing fence at the end of its line. YAMD does not parse the body.
pub fn fenced(p: &mut Parser, node: Node, is_fence: impl Fn(&Token) -> bool + Copy) -> bool {
    let start = p.pos;
    let snap = p.ops.len();
    let Some(fence) = p.eat(is_fence) else {
        return false;
    };

    let untagged_eol = p.eat(eol_or_terminator);
    let start_content = p.span(fence.start..untagged_eol.as_ref().unwrap_or(&fence).end);
    p.ops.push(Op::new_start(node, start_content));

    let scan = p.with_no_stops(|p| {
        if untagged_eol.is_some() || modifier(p) {
            p.eat_until(is_fence)
        } else {
            None
        }
    });

    let Some((body_range, close_range)) = scan else {
        p.pos = start;
        p.ops.truncate(snap);
        return false;
    };

    let end_range = if let Some(eol_range) = p.eat(eol) {
        close_range.start..eol_range.end
    } else if p.at_block_boundary() {
        close_range
    } else {
        p.pos = start;
        p.ops.truncate(snap);
        return false;
    };

    let (body_content, end_content) = p.split_fenced_body(body_range, end_range);
    p.ops.push(Op::new_value(body_content));
    p.ops.push(Op::new_end(node, end_content));
    true
}
