use std::ops::Range;

use crate::lexer::{Lexer, Token, TokenKind};
use crate::op::{Content, Node, Op};

/// Distinguishes unordered (`-`) from ordered (`+`) lists during parsing.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum ListKind {
    /// Unordered list, items prefixed with `-`. Maps to [`Node::UnorderedList`].
    Unordered,
    /// Ordered list, items prefixed with `+`. Maps to [`Node::OrderedList`].
    Ordered,
}

impl ListKind {
    pub(crate) fn node(&self) -> Node {
        match self {
            ListKind::Unordered => Node::UnorderedList,
            ListKind::Ordered => Node::OrderedList,
        }
    }
}

impl TryFrom<&Token> for ListKind {
    type Error = ();

    fn try_from(value: &Token) -> Result<Self, Self::Error> {
        if value.kind == TokenKind::Minus && value.range.len() == 1 {
            Ok(ListKind::Unordered)
        } else if value.kind == TokenKind::Plus && value.range.len() == 1 {
            Ok(ListKind::Ordered)
        } else {
            Err(())
        }
    }
}

/// Defines when the parser should treat the current position as a logical end-of-input.
///
/// Stop conditions are pushed onto a stack via [`Parser::with_eof`] and checked by
/// [`Parser::at_eof`]. This lets nested parsers (e.g., a paragraph inside a collapsible block)
/// stop at their enclosing delimiter without consuming it.
#[derive(Debug, Clone, Copy)]
pub(crate) enum StopCondition {
    /// The line end before a blank line, or the line end of a blank line. Blank lines separate
    /// blocks.
    BlankLine,
    /// Ends a one-line construct. Matches each line end.
    LineEnd,
    /// Ends a collapsible block. Matches `%}` at a line start, and the line end directly before
    /// that `%}`.
    CollapsibleEnd,
    /// Ends a highlight block. Matches `!!` (two bangs) at a line start, and the line end directly
    /// before that `!!`.
    HighlightEnd,
    /// Ends a list item. Matches a list marker of a sibling, parent, or nested item at a line
    /// start, and the line end directly before that marker.
    ListBoundary { level: usize, kind: ListKind },
}

pub(crate) fn is_list_marker(t: &Token, kind: Option<ListKind>) -> bool {
    ListKind::try_from(t).is_ok_and(|k| kind.is_none_or(|want| k == want))
}

fn is_blank_line(t: &Token) -> bool {
    t.kind == TokenKind::Eol && t.is_line_start
}

fn is_highlight_end(t: &Token) -> bool {
    t.kind == TokenKind::Bang && t.is_line_start && t.range.len() == 2
}

fn is_space_1(t: &Token) -> bool {
    t.kind == TokenKind::Space && t.range.len() == 1
}

fn at_list_boundary(
    p: &Parser,
    at: usize,
    current_level: usize,
    max_level: usize,
    kind: ListKind,
) -> bool {
    for level in 0..=max_level {
        let k = if level == current_level {
            Some(kind)
        } else {
            None
        };
        let mut offset = at;
        let matched = if level == 0 {
            p.tokens.get(offset).is_some_and(|t| t.is_line_start) && {
                p.tokens.get(offset).is_some_and(|t| is_list_marker(t, k)) && {
                    offset += 1;
                    p.tokens.get(offset).is_some_and(is_space_1)
                }
            }
        } else {
            p.tokens.get(offset).is_some_and(|t| t.is_line_start) && {
                p.tokens
                    .get(offset)
                    .is_some_and(|t| t.kind == TokenKind::Space && t.range.len() == level)
                    && {
                        offset += 1;
                        p.tokens.get(offset).is_some_and(|t| is_list_marker(t, k)) && {
                            offset += 1;
                            p.tokens.get(offset).is_some_and(is_space_1)
                        }
                    }
            }
        };
        if matched {
            return true;
        }
    }
    false
}

impl StopCondition {
    fn matches(&self, token: &Token, parser: &Parser) -> bool {
        match self {
            Self::BlankLine => {
                token.kind == TokenKind::Eol
                    && (token.is_line_start
                        || parser.tokens.get(parser.pos + 1).is_some_and(is_blank_line))
            }
            Self::LineEnd => token.kind == TokenKind::Eol,
            Self::CollapsibleEnd => {
                (token.kind == TokenKind::CollapsibleEnd && token.is_line_start)
                    || (token.kind == TokenKind::Eol
                        && parser.tokens.get(parser.pos + 1).is_some_and(|t| {
                            t.kind == TokenKind::CollapsibleEnd && t.is_line_start
                        }))
            }
            Self::HighlightEnd => {
                is_highlight_end(token)
                    || (token.kind == TokenKind::Eol
                        && parser
                            .tokens
                            .get(parser.pos + 1)
                            .is_some_and(is_highlight_end))
            }
            Self::ListBoundary { level, kind } => {
                at_list_boundary(parser, parser.pos, *level, *level + 1, *kind)
                    || (token.kind == TokenKind::Eol
                        && at_list_boundary(parser, parser.pos + 1, *level, *level + 1, *kind))
            }
        }
    }
}

/// Token-stream parser that produces a flat [`Op`] sequence.
///
/// Wraps the lexer output with a position cursor, a [`StopCondition`] stack for context-sensitive
/// end-of-input detection, and an output buffer of [`Op`]s.
///
/// Node-specific parsing functions (e.g., `heading`, `paragraph`) receive `&mut Parser`, use
/// [`eat`](Parser::eat)/[`at`](Parser::at) to match tokens, and push results to [`ops`](Parser::ops).
/// On mismatch they restore [`pos`](Parser::pos) and truncate `ops` to backtrack.
pub(crate) struct Parser {
    tokens: Vec<Token>,
    pub(crate) pos: usize,
    eof_stack: Vec<StopCondition>,
    pub(crate) ops: Vec<Op>,
}

impl From<&str> for Parser {
    fn from(input: &str) -> Self {
        Self {
            tokens: Lexer::new(input).collect(),
            pos: 0,
            eof_stack: Vec::new(),
            ops: Vec::new(),
        }
    }
}

impl Parser {
    /// Returns the token at `index`, or `None` if out of bounds.
    #[inline]
    pub(crate) fn get(&self, index: usize) -> Option<&Token> {
        self.tokens.get(index)
    }

    /// Returns the current position and token, or `None` at end-of-stream.
    #[inline]
    pub(crate) fn peek(&self) -> Option<(usize, &Token)> {
        Some((self.pos, self.tokens.get(self.pos)?))
    }

    /// Advances the cursor by one. Does nothing at end-of-stream.
    #[inline]
    pub(crate) fn next(&mut self) {
        if self.pos < self.tokens.len() {
            self.pos += 1;
        }
    }

    /// Consumes the current token if `pred` returns `true`. Returns the token index range on match, or `None` (without advancing) on mismatch.
    #[inline]
    pub(crate) fn eat(&mut self, pred: impl Fn(&Token) -> bool) -> Option<Range<usize>> {
        let token = self.tokens.get(self.pos)?;
        if pred(token) {
            let start = self.pos;
            self.pos += 1;
            Some(start..self.pos)
        } else {
            None
        }
    }

    /// Returns `true` if the current token satisfies `pred`, without consuming it.
    #[inline]
    pub(crate) fn at(&self, pred: impl Fn(&Token) -> bool) -> bool {
        self.peek().is_some_and(|(_, t)| pred(t))
    }

    /// Pushes `cond` onto the stop-condition stack, runs `f`, then pops it.
    /// This scopes a stop condition to a parsing function — nested parsers see the condition
    /// via [`at_eof`](Parser::at_eof) and stop before consuming the delimiter.
    pub(crate) fn with_eof<R>(&mut self, cond: StopCondition, f: impl FnOnce(&mut Self) -> R) -> R {
        self.eof_stack.push(cond);
        let result = f(self);
        self.eof_stack.pop();
        result
    }

    /// Like [`with_eof`](Parser::with_eof) but pushes multiple conditions at once.
    pub(crate) fn with_eofs<R>(
        &mut self,
        conds: &[StopCondition],
        f: impl FnOnce(&mut Self) -> R,
    ) -> R {
        for &c in conds {
            self.eof_stack.push(c);
        }
        let result = f(self);
        for _ in conds {
            self.eof_stack.pop();
        }
        result
    }

    /// Temporarily clears the stop-condition stack for the scope of `f`.
    /// Used when scanning verbatim content (e.g. a fenced code body) whose
    /// bytes must not be interpreted as delimiters of an enclosing block.
    pub(crate) fn with_no_stops<R>(&mut self, f: impl FnOnce(&mut Self) -> R) -> R {
        let saved = std::mem::take(&mut self.eof_stack);
        let result = f(self);
        self.eof_stack = saved;
        result
    }

    /// Returns `true` if at end-of-stream or the current token matches any condition on the stop-condition stack.
    #[inline]
    pub(crate) fn at_eof(&self) -> bool {
        let Some((_, token)) = self.peek() else {
            return true;
        };
        self.eof_stack.iter().any(|cond| cond.matches(token, self))
    }

    /// Changes the token at `pos` to [`Literal`](crate::lexer::TokenKind::Literal).
    /// Used during backtracking to prevent a special character from being re-interpreted
    /// as a delimiter on the next parse attempt.
    pub(crate) fn flip_to_literal(&mut self, pos: usize) {
        if let Some(token) = self.tokens.get_mut(pos) {
            token.kind = TokenKind::Literal;
        }
    }

    /// Returns `true` at the logical end of the input or at a blank line.
    #[inline]
    pub(crate) fn at_block_boundary(&self) -> bool {
        self.at_eof() || self.at(is_blank_line)
    }

    /// Eats one or more consecutive line ends: a block separator.
    pub(crate) fn eat_line_ends(&mut self) -> Option<Range<usize>> {
        let start = self.pos;
        while self.eat(eol).is_some() {}
        (self.pos > start).then_some(start..self.pos)
    }

    /// Scans forward from the current position looking for a token that satisfies `matcher`.
    /// Returns `(before_range, match_range)` on success, where `before_range` covers tokens
    /// before the match and `match_range` covers the matched token. Backtracks to the starting
    /// position if no match is found before EOF or a stop condition.
    pub(crate) fn eat_until(
        &mut self,
        matcher: impl Fn(&Token) -> bool,
    ) -> Option<(Range<usize>, Range<usize>)> {
        let start = self.pos;
        while let Some(token) = self.tokens.get(self.pos) {
            if self.at_eof() {
                break;
            }
            if matcher(token) {
                let before = start..self.pos;
                let match_start = self.pos;
                self.pos += 1;
                return Some((before, match_start..self.pos));
            }
            self.pos += 1;
        }
        self.pos = start;
        None
    }

    /// Parses a run of text and inline constructs. Stops at a stop condition or before a token
    /// that satisfies `until`. Each token that starts no construct becomes part of a text
    /// [`Value`](crate::op::OpKind::Value).
    pub(crate) fn inline_run(
        &mut self,
        until: impl Fn(&Token) -> bool,
        inline: impl Fn(&mut Parser) -> bool,
    ) {
        let mut text_start: Option<usize> = None;
        while !self.at_eof() && !self.at(&until) {
            let pos = self.pos;
            let snap = self.ops.len();
            if inline(self) {
                if let Some(start) = text_start.take() {
                    self.ops.insert(snap, Op::new_value(self.span(start..pos)));
                }
            } else {
                text_start.get_or_insert(pos);
                self.next();
            }
        }
        if let Some(start) = text_start {
            self.ops.push(Op::new_value(self.span(start..self.pos)));
        }
    }

    /// Converts a token index range into [`Content`]
    #[inline]
    pub(crate) fn span(&self, range: Range<usize>) -> Content {
        Content::from_tokens(&self.tokens[range])
    }

    /// Consumes the parser and returns the accumulated operations.
    pub(crate) fn into_ops(self) -> Vec<Op> {
        self.ops
    }
}

/// Token predicate that matches an end-of-line token. Intended for use with [`Parser::eat`]
/// and [`Parser::at`].
pub(crate) fn eol(t: &Token) -> bool {
    t.kind == TokenKind::Eol
}

/// Attempts to eat a sequence of tokens matching the given predicates in order.
/// Returns `Some(start..end)` covering all matched tokens on success, or `None`
/// with the parser position restored on partial or full mismatch.
macro_rules! eat_seq {
    ($p:expr, $($pred:expr),+ $(,)?) => {{
        let start = $p.pos;
        if $( $p.eat($pred).is_some() )&&+ {
            Some(start..$p.pos)
        } else {
            $p.pos = start;
            None
        }
    }};
}

pub(crate) use eat_seq;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::TokenKind;

    #[test]
    fn inline_run_puts_text_around_constructs() {
        let mut p = Parser::from("a _b_ c*d");
        p.inline_run(|t| t.kind == TokenKind::Star, crate::op::italic::italic);
        assert_eq!(
            p.ops,
            vec![
                Op::new_value(p.span(0..1)),
                Op::new_start(Node::Italic, p.span(1..2)),
                Op::new_value(p.span(2..3)),
                Op::new_end(Node::Italic, p.span(3..4)),
                Op::new_value(p.span(4..6)),
            ]
        );
        assert_eq!(p.pos, 6);
    }

    #[test]
    fn eat_matches_and_consumes() {
        let mut p = Parser::from("hello world");
        let result = p.eat(|t| t.kind == TokenKind::Literal);
        assert!(result.is_some());
        assert_eq!(result.unwrap(), 0..1);
        assert_eq!(p.pos, 1);
    }

    #[test]
    fn eat_no_match_does_not_advance() {
        let mut p = Parser::from("hello world");
        let result = p.eat(|t| t.kind == TokenKind::Star);
        assert!(result.is_none());
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn eat_at_eof_returns_none() {
        let mut p = Parser::from("");
        let result = p.eat(|t| t.kind == TokenKind::Literal);
        assert!(result.is_none());
    }

    #[test]
    fn at_matches_without_consuming() {
        let p = Parser::from("hello");
        assert!(p.at(|t| t.kind == TokenKind::Literal));
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn at_no_match() {
        let p = Parser::from("hello");
        assert!(!p.at(|t| t.kind == TokenKind::Star));
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn at_eof_returns_false() {
        let p = Parser::from("");
        assert!(!p.at(|t| t.kind == TokenKind::Literal));
    }

    #[test]
    fn next_at_eof_is_noop() {
        let mut p = Parser::from("");
        p.next();
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn flip_to_literal_out_of_range_is_noop() {
        let mut p = Parser::from("hi");
        p.flip_to_literal(usize::MAX);
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn eat_seq_matches_sequence() {
        let mut p = Parser::from("# hello");
        let result = eat_seq!(p, |t: &Token| t.kind == TokenKind::Hash, |t: &Token| t.kind
            == TokenKind::Space);
        assert!(result.is_some());
        assert_eq!(result.unwrap(), 0..2);
        assert_eq!(p.pos, 2);
    }

    #[test]
    fn eat_seq_backtracks_on_partial_match() {
        let mut p = Parser::from("# hello");
        let result = eat_seq!(p, |t: &Token| t.kind == TokenKind::Hash, |t: &Token| t.kind
            == TokenKind::Star);
        assert!(result.is_none());
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn eat_seq_single_predicate() {
        let mut p = Parser::from("hello");
        let result = eat_seq!(p, |t: &Token| t.kind == TokenKind::Literal);
        assert!(result.is_some());
        assert_eq!(p.pos, 1);
    }

    #[test]
    fn eat_until_finds_match() {
        let mut p = Parser::from("hello\nworld");
        let result = p.eat_until(eol);
        assert!(result.is_some());
        let (before, matched) = result.unwrap();
        assert_eq!(before, 0..1);
        assert_eq!(matched, 1..2);
    }

    #[test]
    fn eat_until_eof_hit() {
        let mut p = Parser::from("hello\n\nworld");
        p.with_eof(StopCondition::BlankLine, |p| {
            let result = p.eat_until(|t: &Token| t.kind == TokenKind::Star);
            assert!(result.is_none());
            assert_eq!(p.pos, 0);
        });
    }

    #[test]
    fn eat_until_no_match_at_eof() {
        let mut p = Parser::from("hello");
        let result = p.eat_until(|t: &Token| t.kind == TokenKind::Star);
        assert!(result.is_none());
        assert_eq!(p.pos, 0);
    }

    #[test]
    fn at_eof_empty_stack_not_at_end() {
        let p = Parser::from("hello");
        assert!(!p.at_eof());
    }

    #[test]
    fn at_eof_empty_stack_at_end() {
        let p = Parser::from("");
        assert!(p.at_eof());
    }

    #[test]
    fn at_eof_blank_line_on_stack() {
        let mut p = Parser::from("hello\n\nworld");
        p.with_eof(StopCondition::BlankLine, |p| {
            assert!(!p.at_eof());
            p.next();
            assert!(p.at_eof());
        });
    }

    #[test]
    fn eof_guard_pops_on_drop() {
        let mut p = Parser::from("hello\n\nworld");
        p.with_eof(StopCondition::BlankLine, |p| {
            p.next();
            assert!(p.at_eof());
        });
        assert!(!p.at_eof());
    }

    #[test]
    fn list_kind_node() {
        assert_eq!(ListKind::Unordered.node(), Node::UnorderedList);
        assert_eq!(ListKind::Ordered.node(), Node::OrderedList);
    }

    #[test]
    fn nested_guards_pop_in_order() {
        let mut p = Parser::from("hello\n\nworld");
        p.with_eof(StopCondition::BlankLine, |p| {
            p.next();
            assert!(p.at_eof());
            p.with_eof(StopCondition::HighlightEnd, |p| {
                assert!(p.at_eof());
            });
            assert!(p.at_eof());
        });
    }
}
