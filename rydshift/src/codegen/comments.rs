//! Leading comments for a generated program.
//!
//! oxc_codegen prints a comment where a node's `span.start` equals the comment's
//! `attached_to`, slicing its text out of `Program::source_text`. A generated AST has no
//! source, so the store owns a buffer of comment texts and hands out anchors into it.

use std::cell::{Cell, RefCell};
use std::fmt;

use oxc_allocator::{Allocator, ArenaVec};
use oxc_ast::{Comment, CommentContent, CommentKind, CommentPosition};
use oxc_span::{SPAN, Span};

/// The comment buffer outgrew the `u32` offsets oxc spans use.
#[derive(Debug)]
pub struct CommentOverflow;

impl fmt::Display for CommentOverflow {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "generated comments exceed the {} byte limit of oxc spans",
            u32::MAX
        )
    }
}

impl std::error::Error for CommentOverflow {}

pub struct CommentStore {
    text: RefCell<String>,
    comments: RefCell<Vec<Comment>>,
    overflowed: Cell<bool>,
}

impl Default for CommentStore {
    fn default() -> Self {
        // Offset 0 is never an anchor: every unanchored node has a span starting at 0.
        Self {
            text: RefCell::new(String::from("\n")),
            comments: RefCell::default(),
            overflowed: Cell::new(false),
        }
    }
}

impl CommentStore {
    /// Registers a JSDoc block and returns the span to give the node it documents.
    /// No lines means no comment, and the node keeps the default span.
    pub fn jsdoc(&self, lines: &[String]) -> Span {
        if lines.is_empty() {
            return SPAN;
        }
        let text = format!("/**\n * {}\n */", lines.join("\n * "));
        self.leading(&text, CommentKind::MultiLineBlock, CommentContent::Jsdoc)
    }

    /// Registers a `//` comment and returns the span to give the node it precedes.
    /// Empty text means no comment, and the node keeps the default span.
    pub fn line(&self, text: &str) -> Span {
        if text.is_empty() {
            return SPAN;
        }
        self.leading(
            &format!("// {text}"),
            CommentKind::Line,
            CommentContent::None,
        )
    }

    fn leading(&self, text: &str, kind: CommentKind, content: CommentContent) -> Span {
        let mut buffer = self.text.borrow_mut();
        let (Ok(start), Ok(end)) = (
            u32::try_from(buffer.len()),
            u32::try_from(buffer.len() + text.len()),
        ) else {
            self.overflowed.set(true);
            return SPAN;
        };
        buffer.push_str(text);
        buffer.push('\n');
        let mut comment = Comment::new(start, end, kind);
        comment.attached_to = start;
        comment.position = CommentPosition::Leading;
        comment.content = content;
        comment.set_preceded_by_newline(true);
        comment.set_followed_by_newline(true);
        self.comments.borrow_mut().push(comment);
        Span::new(start, start)
    }

    /// Moves the comment text and comments into the arena, for `Program::new`.
    pub fn finish<'a>(
        &self,
        allocator: &'a Allocator,
    ) -> Result<(&'a str, ArenaVec<'a, Comment>), CommentOverflow> {
        if self.overflowed.get() {
            return Err(CommentOverflow);
        }
        let text = allocator.alloc_str(&self.text.take());
        let comments = ArenaVec::from_iter_in(self.comments.take(), &allocator);
        Ok((text, comments))
    }
}
