use crate::op::{Content, Node, Op, Parser, image::image};

pub fn images(p: &mut Parser) -> bool {
    let snap = p.ops.len();
    let mut count = 0;
    while image(p) {
        count += 1;
    }

    if count > 1 {
        p.ops
            .insert(snap, Op::new_start(Node::Images, Content::empty()));
        p.ops.push(Op::new_end(Node::Images, Content::empty()));
    }
    count > 0
}

#[cfg(test)]
mod tests {
    use crate::op::{Content, Node, Op, images::images};

    #[test]
    fn happy_path() {
        let mut p = "![a](u)\n![a](u)".into();
        assert!(images(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Images, Content::empty()),
                Op::new_start(Node::Image, p.span(0..1)),
                Op::new_start(Node::Title, p.span(1..2)),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Title, p.span(3..4)),
                Op::new_start(Node::Destination, p.span(4..5)),
                Op::new_value(p.span(5..6)),
                Op::new_end(Node::Destination, p.span(6..7)),
                Op::new_end(Node::Image, p.span(7..8)),
                Op::new_start(Node::Image, p.span(8..9)),
                Op::new_start(Node::Title, p.span(9..10)),
                Op::new_value(p.span(10..11)),
                Op::new_end(Node::Title, p.span(11..12)),
                Op::new_start(Node::Destination, p.span(12..13)),
                Op::new_value(p.span(13..14)),
                Op::new_end(Node::Destination, p.span(14..15)),
                Op::new_end(Node::Image, Content::empty()),
                Op::new_end(Node::Images, Content::empty()),
            ]
        );
    }

    #[test]
    fn no_images_at_all() {
        let mut p = "not an image".into();
        assert!(!images(&mut p));
        assert!(p.ops.is_empty());
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn stops_at_line_that_is_not_an_image() {
        let mut p = "![a](u)\n![a](u)x".into();
        assert!(images(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Image, p.span(0..1)),
                Op::new_start(Node::Title, p.span(1..2)),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Title, p.span(3..4)),
                Op::new_start(Node::Destination, p.span(4..5)),
                Op::new_value(p.span(5..6)),
                Op::new_end(Node::Destination, p.span(6..7)),
                Op::new_end(Node::Image, p.span(7..8)),
            ]
        );
        assert_eq!(p.pos, 8);
    }

    #[test]
    fn new_line_check() {
        let mut p = "![a](u)\n![a](u)\n".into();
        assert!(images(&mut p));
        assert_eq!(
            p.ops,
            vec![
                Op::new_start(Node::Images, Content::empty()),
                Op::new_start(Node::Image, p.span(0..1)),
                Op::new_start(Node::Title, p.span(1..2)),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Title, p.span(3..4)),
                Op::new_start(Node::Destination, p.span(4..5)),
                Op::new_value(p.span(5..6)),
                Op::new_end(Node::Destination, p.span(6..7)),
                Op::new_end(Node::Image, p.span(7..8)),
                Op::new_start(Node::Image, p.span(8..9)),
                Op::new_start(Node::Title, p.span(9..10)),
                Op::new_value(p.span(10..11)),
                Op::new_end(Node::Title, p.span(11..12)),
                Op::new_start(Node::Destination, p.span(12..13)),
                Op::new_value(p.span(13..14)),
                Op::new_end(Node::Destination, p.span(14..15)),
                Op::new_end(Node::Image, p.span(15..16)),
                Op::new_end(Node::Images, Content::empty()),
            ]
        );
    }
}
