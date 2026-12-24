//! The standard library's `From` between the types it converts: text, vectors and what holds
//! a value, primitives, and the clones a borrow is converted to.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::c_str::holds_c_text;
use rydshift_ir::std_item::non_zero::{held_integer, integer_of};
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use crate::body::Lowering;
use crate::body::addressed_references::unplaced_slice;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::integer;

impl Lowering<'_, '_> {
    /// A `String` of `value`, text of the type `ty`: a copy of a `str`'s bytes, or of a
    /// `String`'s, in storage of its own where the crate reads where text lies.
    pub(in crate::calls) fn owned_text(
        &self,
        value: SwiftExpression,
        ty: Option<&Type>,
    ) -> SwiftExpression {
        let text =
            if ty.is_some_and(|ty| matches!(ty.peel_references(), Type::Std(StdType::String, _))) {
                value.member("str")
            } else {
                value
            };
        if self.module.places_viewed_text() {
            return Runtime::RustString
                .value()
                .call_labelled("ownedCopyOf", text);
        }
        Runtime::RustString.value().call(vec![text])
    }

    /// The runtime's method of a `Cow<str>` that gives up its string, where a borrow is copied
    /// into storage of its own if the crate reads where text lies.
    pub(in crate::calls) fn cow_into_string(&self) -> &'static str {
        if self.module.places_viewed_text() {
            "placedIntoString"
        } else {
            "intoString"
        }
    }

    /// `value`, of `source`, as `target` by the standard library's `From`, which `proofs` select:
    /// a `String` of text or of a `char`, a `Vec` of an array, which grows by the layout `layouts`
    /// hands on, or of a deque or a heap, whose buffer it takes, a clone of what a borrow holds,
    /// or a primitive of another, which never loses a value.
    pub(crate) fn converted(
        &self,
        value: SwiftExpression,
        source: &Type,
        target: &Type,
        proofs: &[Proof],
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let pair = (source.peel_references(), target.peel_references());
        // Text and paths, and what holds them, convert by the runtime's witness of the impl.
        if makes_path_text(pair.1)
            && let Some(from) = from_proof(proofs)
        {
            return Some(
                SwiftExpression::TypeName(self.module.witness_type(from, span)?)
                    .member("from")
                    .call(vec![value])
                    .tried(),
            );
        }
        // A C string, and what holds one, converts by the runtime's witness of the impl.
        if (holds_c_text(source) || holds_c_text(target))
            && let Some(from) = from_proof(proofs)
        {
            return Some(
                SwiftExpression::TypeName(self.module.witness_type(from, span)?)
                    .member("from")
                    .call(vec![value])
                    .tried(),
            );
        }
        // A child's stream is made of a descriptor the program holds, and a waker of what an
        // `Arc` shares, by the runtime's witness.
        if matches!(
            target,
            Type::Std(
                StdType::Process(ProcessType::Stdio) | StdType::Waker | StdType::RawWaker,
                _
            )
        ) && source != target
            && let Some(from) = from_proof(proofs)
        {
            return Some(
                SwiftExpression::TypeName(self.module.witness_type(from, span)?)
                    .member("from")
                    .call(vec![value])
                    .tried(),
            );
        }
        // A `NonZero` is the integer it holds, and each `From` of or to one the integers'.
        if held_integer(pair.0).is_some() || held_integer(pair.1).is_some() {
            return self.converted(
                value,
                integer_of(pair.0),
                integer_of(pair.1),
                proofs,
                layouts,
                span,
            );
        }
        // A `&mut str` is read through.
        if let (Type::Str, Type::Std(StdType::String, _)) = pair
            && let Type::Reference { mutable: true, .. } = source
        {
            return Some(self.owned_text(value.member("value"), Some(&Type::Str)));
        }
        // `From<String> for String` is the string itself, its buffer and room kept.
        if matches!(source, Type::Std(StdType::String, _)) && source == target {
            return Some(value);
        }
        if let (Type::Str | Type::Std(StdType::String, _), Type::Std(StdType::String, _)) = pair {
            return Some(self.owned_text(value, Some(source)));
        }
        if let Type::Std(StdType::Cow, parts) = source
            && parts.first() == Some(&Type::Str)
            && matches!(target, Type::Std(StdType::String, _))
        {
            return Some(value.member(self.cow_into_string()).call(Vec::new()));
        }
        if let Type::Std(StdType::Cow, parts) = source
            && parts.first() == Some(&Type::Str)
            && matches!(target, Type::Std(StdType::Box | StdType::Rc, held) if held.first() == Some(&Type::Str))
        {
            let text = value
                .member(self.cow_into_string())
                .call(Vec::new())
                .member("str");
            return Some(
                SwiftExpression::TypeName(self.module.swift_type(target, Some(span))?)
                    .call(vec![text]),
            );
        }
        // A boxed `str` holds the text, copied out of a `String` or a borrow of one.
        if let (Type::Str | Type::Std(StdType::String, _), Type::Std(StdType::Box, boxed)) = pair
            && boxed.first() == Some(&Type::Str)
        {
            let text = if matches!(source, Type::Reference { mutable: true, pointee } if **pointee == Type::Str)
            {
                value.member("value")
            } else if matches!(source, Type::Reference { mutable: true, pointee } if matches!(pointee.as_ref(), Type::Std(StdType::String, _)))
            {
                value.member("value").member("str")
            } else if matches!(pair.0, Type::Std(StdType::String, _)) {
                value.member("str")
            } else {
                value
            };
            // Where the crate reads where text lies, a box of borrowed text is a copy of its own.
            if matches!(source, Type::Reference { .. }) && self.module.places_viewed_text() {
                return Some(
                    Runtime::RustString
                        .value()
                        .member("placedBoxedCopy")
                        .call(vec![text]),
                );
            }
            return Some(
                SwiftExpression::TypeName(self.module.swift_type(target, Some(span))?)
                    .call(vec![text]),
            );
        }
        if let Some(made) =
            self.cloning_conversion(value.clone(), source, target, proofs, layouts, span)
        {
            return made;
        }
        if let Some(made) = self.reshaped(value.clone(), source, target, span) {
            return made;
        }
        // The error of a writer given back, the writer dropped.
        if let (Type::Std(StdType::IntoInnerError, held), Type::Std(StdType::IoError, _)) = pair {
            let Some(writer) = held.first() else {
                self.module
                    .error(span, "rydshift: `IntoInnerError::into_error` of no writer");
                return None;
            };
            let glue = SwiftExpression::Metatype(self.module.drop_glue_type(writer, span)?);
            return Some(value.member("intoError").call(vec![glue]).tried());
        }
        if let (Type::Std(StdType::IoErrorKind, _), Type::Std(StdType::IoError, _)) = pair {
            return Some(
                Runtime::IoError
                    .value()
                    .member("fromKind")
                    .call(vec![value]),
            );
        }
        if let (Type::Int(_) | Type::Float(_), Type::Int(_) | Type::Float(_))
        | (Type::Int(IntType::U8), Type::Char) = pair
        {
            let ty = self.module.swift_type(target, Some(span))?;
            return Some(SwiftExpression::TypeName(ty).call(vec![value]));
        }
        // An array's elements move into the vector, and a `char` is written as its UTF-8.
        if let (Type::Array { .. }, Type::Std(StdType::Vec, _)) = (source, target) {
            let ty = self.module.swift_type(target, Some(span))?;
            let growth = self.vec_growth(layouts, span)?;
            return Some(SwiftExpression::TypeName(ty).call_with(vec![
                Argument {
                    label: Some("elements".to_owned()),
                    value,
                },
                Argument {
                    label: Some("growth".to_owned()),
                    value: growth,
                },
            ]));
        }
        // A deque's and a heap's buffer become the vector's, the deque's elements made contiguous.
        if let (Type::Std(StdType::VecDeque | StdType::BinaryHeap, _), Type::Std(StdType::Vec, _)) =
            (source, target)
        {
            return Some(value.member("intoVec").call(Vec::new()));
        }
        if let (Type::Char, Type::Std(StdType::String, _)) = (source, target) {
            return Some(Runtime::RustString.value().call_labelled("char", value));
        }
        if let (Type::Bool, Type::Int(int)) = pair {
            return Some(
                SwiftExpression::TypeName(Runtime::Integer.ty(vec![integer(*int)]))
                    .member("of")
                    .call(vec![value]),
            );
        }
        if let (Type::Char, Type::Int(int)) = pair {
            return Some(
                SwiftExpression::TypeName(integer(*int)).call(vec![value.member("value")]),
            );
        }
        if let (Type::Int(IntType::U8), Type::Std(StdType::ExitCode, _)) = pair {
            let ty = self.module.swift_type(target, Some(span))?;
            return Some(
                SwiftExpression::TypeName(ty)
                    .member("from")
                    .call(vec![value]),
            );
        }
        if let Some(made) = self.held_conversion(value.clone(), source, target, layouts, span) {
            return made;
        }
        if let Type::Std(StdType::Cow, _) = target
            && let Some((case, held)) = cow_of(source, value.clone())
        {
            let ty = self.module.swift_type(target, Some(span))?;
            // A borrow that keeps its place is made of a slice of none here (`cow_of_place`).
            let kept = matches!(target, Type::Std(_, parts)
                if parts.first().is_some_and(|borrowed| self.module.addressed_slice(borrowed)));
            let held = if kept && case == "Borrowed" {
                unplaced_slice(held)
            } else {
                held
            };
            return Some(SwiftExpression::TypeName(ty).member(case).call(vec![held]));
        }
        // What has no conversion of its own here is made by the witness of the impl, as generic
        // code handed it makes it.
        if let Some(proof) = from_proof(proofs) {
            let witness = self.module.witness_type(proof, span)?;
            return Some(
                SwiftExpression::TypeName(witness)
                    .member("from")
                    .call(vec![value])
                    .tried(),
            );
        }
        self.module.error(
            span,
            "rydshift: a selected standard `From` impl reached no conversion lowering",
        );
        None
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `From` of `argument`, a slice, an array or a vector borrowed, for `target`, a `Cow` whose
    /// borrow keeps where the elements lie. `None` for any other conversion.
    pub(in crate::calls) fn cow_of_place(
        &mut self,
        argument: &'ir Expression,
        target: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let Type::Std(StdType::Cow, parts) = target else {
            return None;
        };
        let borrowed = parts.first()?;
        let Type::Reference {
            mutable: false,
            pointee: source,
        } = &argument.ty
        else {
            return None;
        };
        if !self.module.addressed_slice(borrowed) {
            return None;
        }
        let held = if **source == *borrowed {
            self.addressed(argument, Keeping::Elsewhere, out)
        } else if matches!(**source, Type::Std(StdType::Vec, _)) {
            self.value(argument, out)
                .map(|vector| Runtime::MutSlice.value().call_labelled("vector", vector))
        } else if matches!(**source, Type::Array { .. }) {
            // An array borrowed whole lends all of its elements where they lie.
            self.addressed_array(argument, borrowed, span, out)
        } else {
            return None;
        };
        let made = || {
            let ty = self.module.swift_type(target, Some(span))?;
            Some(
                SwiftExpression::TypeName(ty)
                    .member("Borrowed")
                    .call(vec![held?]),
            )
        };
        Some(made())
    }
}

/// The variant of a `Cow` that `From` makes of `value`, of `source`, and what it holds: a borrow
/// of a slice, an array or a vector borrows its elements, one of text or a `String` its text, and
/// a vector or a `String` is owned.
fn cow_of(source: &Type, value: SwiftExpression) -> Option<(&'static str, SwiftExpression)> {
    match source {
        Type::Std(StdType::Vec | StdType::String, _) => Some(("Owned", value)),
        Type::Reference {
            mutable: false,
            pointee,
        } => match pointee.as_ref() {
            Type::Slice(_) | Type::Str => Some(("Borrowed", value)),
            Type::Std(StdType::String, _) => Some(("Borrowed", value.member("str"))),
            Type::Array { .. } => Some(("Borrowed", SwiftExpression::Whole(Box::new(value)))),
            Type::Std(StdType::Vec, _) => Some((
                "Borrowed",
                SwiftExpression::Whole(Box::new(value.member("elements"))),
            )),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => None,
        },
        Type::Unit
        | Type::RawPointer { .. }
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => None,
    }
}

/// Whether `target` is operating-system text or a path, or a box, a shared pointer or a `Cow` of
/// one, which a `From` of the runtime's makes.
/// The `From` impl a conversion selects: among its proofs, or nested in the blanket `Into`'s
/// that `into` is called through.
fn from_proof(proofs: &[Proof]) -> Option<&Proof> {
    let from = |proof: &&Proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::From);
    proofs.iter().find(from).or_else(|| {
        proofs
            .iter()
            .find_map(|proof| proof.nested.iter().find(from))
    })
}

fn makes_path_text(target: &Type) -> bool {
    let text = |ty: &Type| matches!(ty, Type::Std(StdType::Path(path), _) if path.is_text());
    text(target)
        || matches!(target, Type::Std(StdType::Box | StdType::Rc | StdType::Cow, held)
            if held.first().is_some_and(text))
}
