use crate::{
    lexer::{Token, TokenKind},
    op::{
        Content, Node, Op,
        paragraph::paragraph,
        parser::{ListKind, Parser, StopCondition, eat_seq, eol, is_list_marker},
    },
};

fn is_space(t: &Token) -> bool {
    t.kind == TokenKind::Space && t.range.len() == 1
}

fn list_item(p: &mut Parser, level: usize, kind: Option<ListKind>) -> Option<ListKind> {
    let start = p.pos;
    let line_start = start + usize::from(p.at(eol));
    if !p.get(line_start).is_some_and(|t| t.is_line_start) {
        return None;
    }

    let marker_idx = line_start + if level == 0 { 0 } else { 1 };
    let marker_kind = ListKind::try_from(p.get(marker_idx)?).ok()?;

    // The line end before the marker belongs to this item. A nested list comes before the
    // End(ListItem) of the previous item, so that end op cannot hold it.
    p.eat(eol);
    let marker_range = if level == 0 {
        eat_seq!(p, |t: &Token| is_list_marker(t, kind), is_space)
    } else {
        eat_seq!(
            p,
            |t: &Token| t.kind == TokenKind::Space && t.range.len() == level,
            |t: &Token| is_list_marker(t, kind),
            is_space
        )
    };
    let Some(marker_range) = marker_range else {
        p.pos = start;
        return None;
    };

    let start_content = p.span(start..marker_range.end);
    p.ops.push(Op::new_start(Node::ListItem, start_content));

    p.with_eof(
        StopCondition::ListBoundary {
            level,
            kind: marker_kind,
        },
        |p| {
            paragraph(p);
        },
    );

    if !p.at_eof() {
        list_inner(p, level + 1);
    }

    p.ops.push(Op::new_end(Node::ListItem, Content::empty()));
    Some(marker_kind)
}

fn list_inner(p: &mut Parser, level: usize) -> Option<ListKind> {
    let snap = p.ops.len();
    let list_kind = list_item(p, level, None)?;

    let list_start_idx = snap;
    p.ops.insert(
        list_start_idx,
        Op::new_start(list_kind.node(), Content::empty()),
    );

    while list_item(p, level, Some(list_kind)).is_some() {}

    p.ops.push(Op::new_end(list_kind.node(), Content::empty()));
    Some(list_kind)
}

pub fn list(p: &mut Parser, level: usize) -> bool {
    list_inner(p, level).is_some()
}

#[cfg(test)]
mod tests {
    use crate::op::{Content, Node, Op, list::list, parser::Parser};

    #[test]
    fn parse_unordered() {
        let mut p: Parser = "- level 0\n- level 0".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..6)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(6..7)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn parse_ordered() {
        let mut p: Parser = "+ level 0\n+ same level".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..6)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(6..7)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn parse_mixed() {
        let mut p: Parser = "+ level 0\n - level 0".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..7)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(7..8)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn parse_nested() {
        let mut p: Parser = "- one\n - two".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..7)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(7..8)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn eol() {
        let mut p: Parser = "- one\n - two\n something".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..7)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(7..11)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn mixed_same_level_ordered() {
        let mut p: Parser = "+ level 0\n- same level".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..7)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn mixed_same_level_unordered() {
        let mut p: Parser = "- level 0\n+ same level".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..7)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn multiple_levels_unordered() {
        let mut p: Parser =
            "- Level 0\n - Level 1\n  - Level 2\n - Level 1\n- Level 0\n - Level 1\n  - Level 2\n- Level 0".into()
        ;

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..7)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(7..8)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(8..12)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(12..13)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_start(Node::ListItem, p.span(13..17)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(17..18)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_start(Node::ListItem, p.span(18..21)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(21..22)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(22..26)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(26..27)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(27..31)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(31..32)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_start(Node::ListItem, p.span(32..35)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(35..36)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn multiple_levels_ordered() {
        let mut p: Parser =
            "+ Level 0\n + Level 1\n  + Level 2\n + Level 1\n+ Level 0\n + Level 1\n  + Level 2\n+ Level 0".into()
        ;

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..7)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(7..8)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(8..12)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(12..13)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_start(Node::ListItem, p.span(13..17)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(17..18)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_start(Node::ListItem, p.span(18..21)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(21..22)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(22..26)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(26..27)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(27..31)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(31..32)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_start(Node::ListItem, p.span(32..35)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(35..36)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn empty_body() {
        let mut p: Parser = "- ".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn no_nested_ordered_list() {
        let mut p: Parser = "+ level 0\n + ".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..7)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
            ]
        );
    }

    #[test]
    fn no_nested_unordered_list() {
        let mut p: Parser = "+ level 0\n - ".into();

        assert!(list(&mut p, 0));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::OrderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(0..2)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_start(Node::UnorderedList, Content::empty()),
                Op::new_start(Node::ListItem, p.span(3..7)),
                Op::new_start(Node::Paragraph, Content::empty()),
                Op::new_end(Node::Paragraph, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::UnorderedList, Content::empty()),
                Op::new_end(Node::ListItem, Content::empty()),
                Op::new_end(Node::OrderedList, Content::empty()),
            ]
        );
    }
}
