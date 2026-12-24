//! `str`'s methods of a pattern, each the runtime's `Str`'s of its name, handed the pattern as a
//! `StrPattern`: a `char`, text, any of an array or a slice of `char`s, or a closure of a `char`.

use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Cloning, Type};

use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::swift::{Expression as SwiftExpression, Statement};

/// A method of `str` that searches by a pattern.
#[derive(Clone, Copy)]
pub(in crate::calls) enum Searched {
    Split,
    Rsplit,
    SplitTerminator,
    RsplitTerminator,
    SplitInclusive,
    Splitn,
    Rsplitn,
    Matches,
    Rmatches,
    MatchIndices,
    RmatchIndices,
    SplitOnce,
    RsplitOnce,
    Replace,
    Replacen,
    TrimMatches,
    TrimStartMatches,
    TrimEndMatches,
}

/// When a method's search runs: as the iterator it gives is stepped, or before it returns,
/// which may panic where a closure does.
#[derive(Clone, Copy)]
enum Searching {
    Stepped,
    AtOnce,
}

impl Searched {
    /// The runtime's name of the method, and when it searches.
    fn method(self) -> (&'static str, Searching) {
        match self {
            Self::Split => ("split", Searching::Stepped),
            Self::Rsplit => ("rsplit", Searching::Stepped),
            Self::SplitTerminator => ("splitTerminator", Searching::Stepped),
            Self::RsplitTerminator => ("rsplitTerminator", Searching::Stepped),
            Self::SplitInclusive => ("splitInclusive", Searching::Stepped),
            Self::Splitn => ("splitn", Searching::Stepped),
            Self::Rsplitn => ("rsplitn", Searching::Stepped),
            Self::Matches => ("matches", Searching::Stepped),
            Self::Rmatches => ("rmatches", Searching::Stepped),
            Self::MatchIndices => ("matchIndices", Searching::Stepped),
            Self::RmatchIndices => ("rmatchIndices", Searching::Stepped),
            Self::SplitOnce => ("splitOnce", Searching::AtOnce),
            Self::RsplitOnce => ("rsplitOnce", Searching::AtOnce),
            Self::Replace => ("replace", Searching::AtOnce),
            Self::Replacen => ("replacen", Searching::AtOnce),
            Self::TrimMatches => ("trimMatches", Searching::AtOnce),
            Self::TrimStartMatches => ("trimStartMatches", Searching::AtOnce),
            Self::TrimEndMatches => ("trimEndMatches", Searching::AtOnce),
        }
    }

    /// Whether the search runs as the iterator it gives is stepped.
    pub(in crate::calls) fn stepped(self) -> bool {
        match self.method().1 {
            Searching::Stepped => true,
            Searching::AtOnce => false,
        }
    }

    /// Where the pattern is among the arguments, the text first: after the count of a `splitn`.
    fn pattern_position(self) -> usize {
        match self {
            Self::Splitn | Self::Rsplitn => 2,
            Self::Split
            | Self::Rsplit
            | Self::SplitTerminator
            | Self::RsplitTerminator
            | Self::SplitInclusive
            | Self::Matches
            | Self::Rmatches
            | Self::MatchIndices
            | Self::RmatchIndices
            | Self::SplitOnce
            | Self::RsplitOnce
            | Self::Replace
            | Self::Replacen
            | Self::TrimMatches
            | Self::TrimStartMatches
            | Self::TrimEndMatches => 1,
        }
    }
}

/// How a pattern of its Rust type is made the runtime's `StrPattern`.
enum PatternShape {
    Char,
    Text,
    OwnedText,
    CharArray,
    CharArrayRef,
    CharSlice,
    Closure,
    MutClosure,
    Owned,
    /// A closure that tracks its caller, handed the line of `MultiCharEq::matches`, where Rust's
    /// searcher calls it, or the locations the library is known to hand it.
    Tracked(Option<Box<[SwiftExpression; 2]>>),
}

impl PatternShape {
    fn made(self, value: SwiftExpression) -> SwiftExpression {
        let chars = |held: SwiftExpression, form: &str| {
            (
                "chars",
                vec![held, SwiftExpression::Implicit(form.to_owned())],
            )
        };
        let (case, held) = match self {
            Self::Char => ("char", vec![value]),
            Self::Text => ("text", vec![value]),
            Self::OwnedText => ("text", vec![value.member("str")]),
            Self::CharArray => chars(SwiftExpression::Whole(Box::new(value)), "array"),
            Self::CharArrayRef => chars(SwiftExpression::Whole(Box::new(value)), "arrayRef"),
            Self::CharSlice => chars(value, "slice"),
            Self::Closure => ("predicate", vec![value]),
            Self::MutClosure => ("predicate", vec![value.member("value")]),
            Self::Owned => ("owned", vec![value]),
            Self::Tracked(None) => {
                return SwiftExpression::Implicit("tracked".to_owned()).call(vec![value]);
            }
            Self::Tracked(Some(callers)) => {
                let [caller, trait_caller] = *callers;
                return SwiftExpression::Implicit("tracked".to_owned()).call(vec![
                    value,
                    caller,
                    trait_caller,
                ]);
            }
        };
        SwiftExpression::Implicit(case.to_owned()).call(held)
    }
}

/// Whether the searcher of `searched` owns its pattern, of `arguments`: a closure whose clone
/// copies what it holds, which a clone of the iterator that steps the search clones, as Rust's
/// clone of its searcher does.
pub(in crate::calls) fn searcher_owns(searched: Searched, arguments: &[Expression]) -> bool {
    searched.stepped()
        && arguments
            .get(searched.pattern_position())
            .is_some_and(|pattern| {
                matches!(
                    pattern.ty,
                    Type::Function {
                        cloning: Cloning::Remakes,
                        ..
                    }
                )
            })
}

impl<'ir> Lowering<'ir, '_> {
    /// `searched` of the text `arguments` begin with, whose values are `values`.
    pub(in crate::calls) fn searched(
        &mut self,
        searched: Searched,
        values: Vec<SwiftExpression>,
        arguments: &[Expression],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let position = searched.pattern_position();
        let Some(pattern) = arguments.get(position) else {
            self.module.error(
                span,
                "rydshift: a method of text by a pattern without its pattern",
            );
            return None;
        };
        let shape = match &pattern.kind {
            ExpressionKind::Coerce {
                kind: CoercionKind::Tracking,
                ..
            } => PatternShape::Tracked(None),
            ExpressionKind::Coerce {
                kind:
                    CoercionKind::Located {
                        caller,
                        trait_caller,
                    },
                ..
            } => PatternShape::Tracked(Some(Box::new([
                self.caller_location(*caller, span)?,
                self.caller_location(*trait_caller, span)?,
            ]))),
            _ if searcher_owns(searched, arguments) => PatternShape::Owned,
            _ => self.pattern_shape(&pattern.ty, span)?,
        };
        let mut values = values.into_iter();
        let Some(text) = values.next() else {
            self.module
                .error(span, "rydshift: a method of text without the text");
            return None;
        };
        let mut shape = Some(shape);
        let handed = values
            .enumerate()
            .map(|(index, value)| match shape.take() {
                Some(made) if index.checked_add(1) == Some(position) => made.made(value),
                kept => {
                    shape = kept;
                    value
                }
            })
            .collect();
        let (name, searching) = searched.method();
        let called = text.member(name).call(handed);
        Some(match searching {
            Searching::Stepped => called,
            Searching::AtOnce => called.tried(),
        })
    }

    /// `searched` of a call whose arguments are not yet evaluated, which gives a value of
    /// `output`. A closure pattern that owns a value is dropped as the search ends, or held by
    /// the iterator that searches as it is stepped.
    pub(in crate::calls) fn text_search(
        &mut self,
        searched: Searched,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?;
        let owned = if searcher_owns(searched, arguments) {
            Vec::new()
        } else {
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?
        };
        let made = self.searched(searched, values, arguments, span)?;
        self.patterns_released(made, owned, searched.stepped(), output, span)
    }

    /// `made`, a search by each closure of `owned`: one an iterator that steps the search holds,
    /// where `stepped`, and one dropped once the search ends otherwise.
    pub(in crate::calls) fn patterns_released(
        &self,
        made: SwiftExpression,
        owned: Vec<SwiftExpression>,
        stepped: bool,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !stepped {
            return self.dropping_owned_after_made(made, owned, output, span);
        }
        Some(owned.into_iter().fold(made, |made, owning| {
            made.member("holding").call(vec![owning])
        }))
    }

    /// How a pattern of `ty` is made the runtime's sealed `Pattern` shape.
    fn pattern_shape(&self, ty: &Type, span: SpanId) -> Option<PatternShape> {
        if let Type::Function { .. } = ty {
            return Some(PatternShape::Closure);
        }
        if let Type::Reference { mutable, pointee } = ty
            && let Type::Function { .. } = **pointee
        {
            return Some(if *mutable {
                PatternShape::MutClosure
            } else {
                PatternShape::Closure
            });
        }
        // `&[char; N]` is a pattern of its own, beside `[char; N]`.
        if let Type::Reference { pointee, .. } = ty
            && matches!(&**pointee, Type::Array { element, .. } if **element == Type::Char)
        {
            return Some(PatternShape::CharArrayRef);
        }
        let shape = match ty.peel_references() {
            Type::Char => PatternShape::Char,
            Type::Str => PatternShape::Text,
            Type::Std(StdType::String, _) => PatternShape::OwnedText,
            Type::Array { element, .. } if **element == Type::Char => PatternShape::CharArray,
            Type::Slice(element) if **element == Type::Char => PatternShape::CharSlice,
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => {
                self.module.error(
                    span,
                    "rydshift: rustc resolved a text pattern outside the sealed `Pattern` implementations",
                );
                return None;
            }
        };
        Some(shape)
    }
}
