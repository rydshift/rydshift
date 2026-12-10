//! The library's functions of text by patterns and of slices that take more than their operands:
//! `strip_circumfix`, `trim_prefix` and `trim_suffix`, each pattern matched by its type;
//! `copy_from_slice` and `copy_within`, handed where they are called; `fill_with`, handed the
//! elements' glue; and `split_first` and `split_last`, of the slice's element type.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::iterators::owning::Called;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};

/// A change of a slice that reports a panic where it is called.
#[derive(Clone, Copy)]
pub(in crate::calls) enum LocatedChange {
    /// `copy_from_slice`, of slices of different lengths.
    CopyFromSlice,
    /// `copy_within`, of a range or a destination outside the slice.
    CopyWithin,
}

impl LocatedChange {
    /// The runtime's method, and how many operands the call has, the slice among them.
    fn method(self) -> (&'static str, usize) {
        match self {
            LocatedChange::CopyFromSlice => ("copyFromSlice", 2),
            LocatedChange::CopyWithin => ("copyWithin", 3),
        }
    }
}

/// Which end of text `trim_prefix` or `trim_suffix` trims.
#[derive(Clone, Copy)]
pub(super) enum Trimmed {
    Prefix,
    Suffix,
}

/// Which end of a slice `split_first` or `split_last` splits off.
#[derive(Clone, Copy)]
pub(super) enum Split {
    First,
    Last,
}

/// What a slice of `ty`, behind its references, holds.
pub(super) fn element(ty: &Type) -> Option<&Type> {
    match ty.peel_references() {
        Type::Slice(element) | Type::Array { element, .. } => Some(element),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The operands of `arguments`, which must be `count`.
    fn counted_operands(
        &mut self,
        arguments: &'ir [Expression],
        count: usize,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let values = self.operands(arguments.iter(), out)?;
        if values.len() != count {
            self.module.error(
                span,
                "rydshift: a function of the library without each of its operands",
            );
            return None;
        }
        Some(values)
    }

    /// `str::strip_circumfix`: the text without `prefix`, then without `suffix`, where it has both.
    pub(super) fn strip_circumfix(
        &mut self,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.counted_operands(arguments, 3, span, out)?.into_iter();
        let (Some(text), Some(prefix), Some(suffix)) =
            (values.next(), values.next(), values.next())
        else {
            return None;
        };
        let (Some(prefix_argument), Some(suffix_argument)) = (arguments.get(1), arguments.get(2))
        else {
            return None;
        };
        let suffix = if self.settled(&suffix) {
            suffix
        } else {
            self.spill(suffix, out)
        };
        let unprefixed =
            self.patterned_by(text, "stripPrefix", &prefix_argument.ty, prefix, span)?;
        let stripped = self.patterned_by(
            SwiftExpression::name("unprefixed"),
            "stripSuffix",
            &suffix_argument.ty,
            suffix,
            span,
        )?;
        Some(
            unprefixed
                .member("flatMap")
                .call(vec![SwiftExpression::Closure {
                    params: vec![("unprefixed".to_owned(), Runtime::Str.ty(Vec::new()))],
                    throws: Some(crate::runtime::thrown::panics()),
                    output: SwiftType::Named {
                        path: vec!["Swift".to_owned(), "Optional".to_owned()],
                        arguments: vec![Runtime::Str.ty(Vec::new())],
                    },
                    body: vec![Statement::Return(Some(stripped))],
                }])
                .tried(),
        )
    }

    /// `str::trim_prefix` or `trim_suffix`: the text without the pattern at that end, or all of
    /// it where it has none there.
    pub(super) fn trim_affix(
        &mut self,
        trimmed: Trimmed,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.counted_operands(arguments, 2, span, out)?.into_iter();
        let (Some(text), Some(pattern), Some(argument)) =
            (values.next(), values.next(), arguments.get(1))
        else {
            return None;
        };
        let text = if self.settled(&text) {
            text
        } else {
            self.spill(text, out)
        };
        let name = match trimmed {
            Trimmed::Prefix => "stripPrefix",
            Trimmed::Suffix => "stripSuffix",
        };
        let stripped = self.patterned_by(text.clone(), name, &argument.ty, pattern, span)?;
        Some(SwiftExpression::Binary {
            operator: "??",
            lhs: Box::new(stripped),
            rhs: Box::new(text),
        })
    }

    /// `change` of the slice that is the first of `arguments`, handed the rest and where it is
    /// called, which is where it reports a panic.
    pub(super) fn located_slice_change(
        &mut self,
        change: LocatedChange,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (method, count) = change.method();
        let mut values = self
            .counted_operands(arguments, count, span, out)?
            .into_iter();
        let target = values.next()?;
        let Some(caller) = call.caller else {
            self.module.error(
                span,
                "rydshift: a slice's `copy_from_slice` or `copy_within` without where it is called",
            );
            return None;
        };
        let location = self.caller_location(caller, span)?;
        let mut handed: Vec<Argument> = values.map(Argument::unlabelled).collect();
        handed.push(Argument {
            label: Some("at".to_owned()),
            value: location,
        });
        Some(target.member(method).call_with(handed).tried())
    }

    /// `<[T]>::fill_with`: each element replaced by what the closure makes, the old one dropped
    /// by its glue.
    pub(super) fn fill_with(
        &mut self,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(element) = arguments.first().and_then(|slice| element(&slice.ty)) else {
            // rustc makes the receiver the slice the method is of.
            self.module
                .error(span, "rydshift: `fill_with` of what rustc made no slice");
            return None;
        };
        let mut values = self.counted_operands(arguments, 2, span, out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        let mut values = values.into_iter();
        let (Some(slice), Some(make)) = (values.next(), values.next()) else {
            return None;
        };
        let mut handed = vec![make];
        if self.module.has_glue(element, span)? {
            handed.push(self.module.dropping_closure(element, span)?);
        }
        let filled = slice.member("fillWith").call(handed).tried();
        if owned.is_empty() {
            return Some(filled);
        }
        self.dropping_after_made(filled, owned, output, span)
    }

    /// `<[T]>::split_first` or `split_last` of a shared slice.
    pub(super) fn split_end(
        &mut self,
        split: Split,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(element) = arguments.first().and_then(|slice| element(&slice.ty)) else {
            self.module
                .error(span, "rydshift: a split of what rustc made no slice");
            return None;
        };
        let values = self.counted_operands(arguments, 1, span, out)?;
        let name = match split {
            Split::First => "splitFirst",
            Split::Last => "splitLast",
        };
        Some(
            SwiftExpression::TypeName(Runtime::Slices.ty(vec![self.ty(element, span)?]))
                .member(name)
                .call(values),
        )
    }
}
