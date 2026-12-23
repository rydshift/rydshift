//! The witnesses of the standard library's `TryFrom` impls that make an array, a borrow of one, a
//! boxed one or an `Rc` of one of a slice, a vector, a boxed slice or an `Rc` of a slice, each
//! handed the array's length as a const.

use rydshift_ir::call::ConstArgument;
use rydshift_ir::expression::Literal;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{ArrayLength, IntType, Type};

use super::super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{Conversion, Runtime};
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of the `TryFrom` that makes `target`, an array of the elements `source` holds,
    /// where it is one. `None` where `target` is no array made of `source`.
    pub(crate) fn array_try_from(
        &self,
        source: &Type,
        target: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let swift = |ty: &Type| self.swift_type(ty, Some(span));
        let witness = |family: Conversion, arguments: Vec<Option<SwiftType>>| {
            let arguments: Option<Vec<SwiftType>> = arguments.into_iter().collect();
            Some(arguments.map(|arguments| runtime_type(Runtime::Conversion(family), arguments)))
        };
        let lent_slice = |element: &Type| match source {
            Type::Reference { mutable, pointee } if matches!(pointee.as_ref(), Type::Slice(held) if **held == *element) => {
                Some(*mutable)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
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
        };
        let vector_of = |element: &Type| matches!(source, Type::Std(StdType::Vec, held) if held.first() == Some(element));
        let reader = |mutable: bool, element: &Type| {
            let read = if mutable || self.held_reference(source) {
                Conversion::ReadMutSlice
            } else {
                Conversion::ReadSlice
            };
            Some(runtime_type(
                Runtime::Conversion(read),
                vec![swift(element)?],
            ))
        };
        // An array of a borrowed slice, or of a vector.
        if let Type::Array { element, length } = target {
            if let Some(mutable) = lent_slice(element) {
                return witness(
                    Conversion::ArrayOfSlice,
                    vec![reader(mutable, element), self.length_kind(length, span)],
                );
            }
            if vector_of(element) {
                return witness(
                    Conversion::ArrayOfVec,
                    vec![
                        swift(element),
                        self.length_kind(length, span),
                        self.drop_glue_type(source, span),
                    ],
                );
            }
        }
        // A borrow of an array, of a borrow of a slice: a shared one is the array Swift holds,
        // and a `&mut` the place of the elements the slice lends.
        if let Type::Reference { mutable, pointee } = target
            && let Type::Array { element, length } = pointee.as_ref()
            && lent_slice(element) == Some(*mutable)
        {
            if *mutable || self.held_reference(target) && self.held_reference(source) {
                return witness(
                    Conversion::ArrayLentOfSlice,
                    vec![swift(element), self.length_kind(length, span)],
                );
            }
            return witness(
                Conversion::ArrayOfSlice,
                vec![reader(false, element), self.length_kind(length, span)],
            );
        }
        // An `Rc` of an array, of an `Rc` of a slice: the same allocation's counts.
        if let Type::Std(StdType::Rc, held) = target
            && let Some(Type::Array { element, length }) = held.first()
            && matches!(source, Type::Std(StdType::Rc, shared) if matches!(shared.first(), Some(Type::Slice(part)) if **part == **element))
        {
            return witness(
                Conversion::RcArrayOfRcSlice,
                vec![
                    swift(element),
                    self.length_kind(length, span),
                    self.drop_glue_type(source, span),
                ],
            );
        }
        // A boxed array, of a vector or a boxed slice.
        if let Type::Std(StdType::Box, held) = target
            && let Some(Type::Array { element, length }) = held.first()
        {
            let boxed_slice = matches!(
                source,
                Type::Std(StdType::Box, boxed) if matches!(boxed.first(), Some(Type::Slice(part)) if **part == **element)
            );
            let family = if vector_of(element) {
                Conversion::BoxArrayOfVec
            } else if boxed_slice {
                Conversion::BoxArrayOfBoxSlice
            } else {
                return None;
            };
            return witness(
                family,
                vec![
                    swift(element),
                    self.length_kind(length, span),
                    self.drop_glue_type(source, span),
                ],
            );
        }
        None
    }

    /// The `ConstValue` kind that gives an array's `length`: a constant's enum, or the kind of
    /// the const parameter it is.
    fn length_kind(&self, length: &ArrayLength, span: SpanId) -> Option<SwiftType> {
        match length {
            ArrayLength::Constant(count) => self.const_value_type(
                &Literal::Int {
                    magnitude: u128::from(*count),
                    negative: false,
                },
                &Type::Int(IntType::Usize),
                span,
            ),
            ArrayLength::Parameter(parameter) => self
                .const_argument_kinds(&[ConstArgument::Parameter(parameter.clone())], span)?
                .into_iter()
                .next(),
            ArrayLength::Computed(computed) => self
                .const_argument_kinds(
                    &[ConstArgument::Built {
                        expression: computed.expression.clone(),
                        key: computed.key.clone(),
                    }],
                    span,
                )?
                .into_iter()
                .next(),
        }
    }
}
