use crate::{
    lexer::Token,
    op::{Node, Op, Parser, modifier::modifier, parser::eol},
};

/// Parses a fenced block: an opening fence, an optional modifier to the line end, the body, and a
/// closing fence. The closing fence is the first fence at a line start with nothing after it on its
/// line. YAMD does not parse the body.
pub fn fenced(p: &mut Parser, node: Node, is_fence: impl Fn(&Token) -> bool + Copy) -> bool {
    let start = p.pos;
    let snap = p.ops.len();
    let Some(fence) = p.eat(is_fence) else {
        return false;
    };

    let untagged_eol = p.eat(eol);
    let start_content = p.span(fence.start..untagged_eol.as_ref().unwrap_or(&fence).end);
    p.ops.push(Op::new_start(node, start_content));

    let scan = p.with_no_stops(|p| {
        if untagged_eol.is_none() && !modifier(p) {
            return None;
        }
        let body_start = p.pos;
        loop {
            let (_, close) = p.eat_until(is_fence)?;
            if p.at(eol) || p.peek().is_none() {
                return Some((body_start..close.start, close));
            }
        }
    });

    let Some((body_range, close_range)) = scan else {
        p.pos = start;
        p.ops.truncate(snap);
        return false;
    };

    let end_range = p.eat(eol).map_or(close_range.clone(), |eol_range| {
        close_range.start..eol_range.end
    });

    // The line end before the closing fence belongs to the end op. With an empty body, that line
    // end is the opening one, and the start op holds it.
    let split = if body_range.is_empty() {
        body_range.end
    } else {
        body_range.end - 1
    };

    p.ops.push(Op::new_value(p.span(body_range.start..split)));
    p.ops.push(Op::new_end(node, p.span(split..end_range.end)));
    true
}
