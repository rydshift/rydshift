//! The records of a trait object's impls whose methods Rust never calls: each takes the value by
//! value, and an unsized object is none, so each throws where it is called.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::TsCodegen;
use crate::runtime::trait_records::TraitMethod;

/// What an operator's record throws, applied to a trait object.
const UNMOVED: &str = "rydshift: an operator applied to a trait object, which Rust cannot move";

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `held`, a trait whose methods take the value by value, of a trait object
    /// whose type is `object`, of the trait or of a trait it is a supertrait of: each method
    /// throws where it is called, as Rust calls none on an unsized value.
    pub(super) fn holding_record(
        &self,
        held: StdTrait,
        vtable: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let object = &vtable.trait_ref.self_ty;
        let (method, message) = match held {
            StdTrait::Binary(op) => {
                let Some(method) = TraitMethod::of_binary(op) else {
                    self.error(
                        span,
                        "rydshift: an operator's object of an operator no trait overloads",
                    );
                    return None;
                };
                (method, UNMOVED)
            }
            StdTrait::Unary(op) => (TraitMethod::of_unary(op), UNMOVED),
            StdTrait::Termination => (
                TraitMethod::Report,
                "rydshift: a trait object's `report`, which Rust cannot call on an unsized value",
            ),
            StdTrait::IntoIterator => return self.iterable_object_record(vtable, span),
            StdTrait::SliceIndex => return self.slice_index_object_record(object, span),
            StdTrait::Fmt(_)
            | StdTrait::Wake
            | StdTrait::LocalWake
            | StdTrait::Descriptor(_)
            | StdTrait::Clone
            | StdTrait::Copy
            | StdTrait::PartialEq
            | StdTrait::Eq
            | StdTrait::PartialOrd
            | StdTrait::Ord
            | StdTrait::Hash
            | StdTrait::Hasher
            | StdTrait::FmtWrite
            | StdTrait::IoWrite
            | StdTrait::IoRead
            | StdTrait::BufRead
            | StdTrait::Seek
            | StdTrait::BuildHasher
            | StdTrait::Default
            | StdTrait::StructuralPartialEq
            | StdTrait::TrivialClone
            | StdTrait::Iterator
            | StdTrait::Freeze
            | StdTrait::Tuple
            | StdTrait::FusedIterator
            | StdTrait::TrustedLen
            | StdTrait::Sized
            | StdTrait::MetaSized
            | StdTrait::Assign(_)
            | StdTrait::Deref
            | StdTrait::DerefMut
            | StdTrait::Index
            | StdTrait::IndexMut
            | StdTrait::From
            | StdTrait::FromStr
            | StdTrait::TryFrom
            | StdTrait::Into
            | StdTrait::TryInto
            | StdTrait::FromIterator
            | StdTrait::Drop
            | StdTrait::Future
            | StdTrait::Try
            | StdTrait::FromResidual
            | StdTrait::Residual
            | StdTrait::Fn
            | StdTrait::FnMut
            | StdTrait::FnOnce
            | StdTrait::Error
            | StdTrait::Destruct
            | StdTrait::Send
            | StdTrait::Sync
            | StdTrait::UnwindSafe
            | StdTrait::RefUnwindSafe
            | StdTrait::Unpin
            | StdTrait::ConstParamTy
            | StdTrait::DerefPure
            | StdTrait::Any
            | StdTrait::View(_)
            | StdTrait::ToString
            | StdTrait::ToOwned
            | StdTrait::DoubleEndedIterator
            | StdTrait::ExactSizeIterator
            | StdTrait::Sum
            | StdTrait::Product
            | StdTrait::Extend
            | StdTrait::RangeBounds
            | StdTrait::AtomicPrimitive => {
                self.error(
                    span,
                    "rydshift: the impl of a trait object that only holds its value, of a trait whose methods reach into it",
                );
                return None;
            }
        };
        Some(self.never_called_record(&[method], message))
    }

    /// `{ intoIter, intoIter_0 }` of `IntoIterator` of an object of it, or of a trait it is a
    /// supertrait of: `into_iter` throws, as Rust never calls it on an unsized value, and the
    /// record of `Iterator` of what it makes is that type's, which the vtable proof carries.
    fn iterable_object_record(&self, vtable: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let Some(made) = vtable
            .nested
            .iter()
            .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator))
        else {
            self.error(
                span,
                "rydshift: an `IntoIterator` proof without the proof of what it makes",
            );
            return None;
        };
        let js = &self.js;
        let thrown = js.throw_stmt(js.construct(
            js.ident("TypeError"),
            [js.string(
                "rydshift: a trait object's `into_iter`, which Rust cannot call on an unsized value",
            )],
        ));
        Some(js.object([
            (
                TraitMethod::IntoIter.as_str().to_string(),
                js.arrow(Vec::new(), Some(js.ty_never()), vec![thrown]),
            ),
            (
                self.associated_bound_member_name(
                    &AssociatedTypeId::Std(StdAssociatedType::IntoIter),
                    0,
                )?,
                self.iterator_record(made, span)?,
            ),
        ]))
    }

    /// `{ get, getMut, index, indexMut }` of `SliceIndex` of an object of it, which Rust never
    /// calls, as each takes the index by value; with the glue of what it reaches where that is an
    /// element, as the record of a position carries.
    fn slice_index_object_record(&self, object: &Type, span: SpanId) -> Option<JsExpression<'a>> {
        let output = match object {
            Type::TraitObject(object) => object
                .associated
                .iter()
                .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Output))
                .map(|(_, output)| output),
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
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => None,
        };
        let Some(output) = output else {
            self.error(
                span,
                "rydshift: a trait object without the type it binds its trait's associated type to",
            );
            return None;
        };
        let record = self.never_called_record(
            &[
                TraitMethod::SliceIndexGet,
                TraitMethod::SliceIndexGetMut,
                TraitMethod::Index,
                TraitMethod::IndexMut,
            ],
            "rydshift: a trait object's `SliceIndex` method, which Rust cannot call on an unsized value",
        );
        Some(if matches!(output, Type::Slice(_) | Type::Str) {
            record
        } else {
            self.with_associated_glue(record, StdAssociatedType::Output, output)
        })
    }

    /// `{ method, ... }`, each of which throws `message` where it is called, as Rust never calls
    /// it.
    fn never_called_record(&self, methods: &[TraitMethod], message: &str) -> JsExpression<'a> {
        let js = &self.js;
        js.object(methods.iter().map(|method| {
            let thrown = js.throw_stmt(js.construct(js.ident("TypeError"), [js.string(message)]));
            (
                method.as_str().to_string(),
                js.arrow(Vec::new(), Some(js.ty_never()), vec![thrown]),
            )
        }))
    }
}
