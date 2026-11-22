//! Text sliced at a range, at char boundaries as Rust's `SliceIndex<str>` is: by its `index`,
//! which panics, or its `get`.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::got;
use super::ranges::Range;
use crate::body::Lowering;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

/// How text is sliced at a range: `index`, which panics where the range does not slice it, or
/// `get`, which gives none.
#[derive(Clone, Copy)]
pub(crate) enum TextSlice {
    Index,
    Get,
}

impl<'ir> Lowering<'ir, '_> {
    /// The text of `base`, a `str` or a `String`, at the range `index`, sliced at char boundaries
    /// as Rust's `SliceIndex<str>` is: by its `index`, which panics, or its `get`.
    pub(crate) fn text_sliced(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        slice: TextSlice,
        location: Option<SwiftExpression>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // Text is indexed by the ranges of `usize` and pairs of bounds, which a `SliceIndex` the
        // driver models none of could add to.
        let Some(range) = Range::of(index) else {
            self.module.error(
                span,
                "rydshift: an index of text by what is no range of positions",
            );
            return None;
        };
        let owned = matches!(base.ty.peel_references(), Type::Std(StdType::String, _));
        let of_text = |text: SwiftExpression| {
            if owned { text.member("str") } else { text }
        };
        // `..` is the whole text.
        let Some((member, bounds)) = range.member() else {
            let text = of_text(self.whole(base, &range, span, out)?);
            return Some(match slice {
                TextSlice::Index => text,
                TextSlice::Get => {
                    SwiftExpression::TypeName(SwiftType::named("Swift", &["Optional"]))
                        .member("some")
                        .call(vec![text])
                }
            });
        };
        let mut values = self
            .operands(std::iter::once(base).chain(bounds), out)?
            .into_iter();
        let Some(text) = values.next() else {
            self.module.error(span, "rydshift: an index with no base");
            return None;
        };
        let Some(arguments) = self.range_arguments(&range, values, out) else {
            self.module
                .error(span, "rydshift: an end of a range without its value");
            return None;
        };
        let text = of_text(text);
        Some(match slice {
            TextSlice::Index => {
                let Some(location) = location else {
                    self.module.error(
                        span,
                        "rydshift: a checked index without its caller location",
                    );
                    return None;
                };
                let mut labelled: Vec<_> =
                    arguments.into_iter().map(Argument::unlabelled).collect();
                labelled.push(Argument {
                    label: Some("at".to_owned()),
                    value: location,
                });
                text.member(member).call_with(labelled).tried()
            }
            TextSlice::Get => text.member(&got(member)).call(arguments),
        })
    }
}
