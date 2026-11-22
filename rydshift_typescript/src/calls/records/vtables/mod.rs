//! The record of a trait proved for a trait object by its vtable: a trait of the crate's, whose
//! `Self` is an object of it, or of the standard library's, of an object of it or of a trait it
//! is a supertrait of.

mod forwarding;
mod never_called;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::dynamic::{AnyMember, DynField, DynRecord};
use crate::runtime::iterator::{IterMethod, IteratorRecordMethod};
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `bound`, a trait of the crate proved for a trait object by its vtable: each
    /// method calls the object's own, through the vtable the object carries, which holds the
    /// record of the trait at `steps` from the object's own trait. A supertrait's record is its
    /// member, made the same way. A method generic of its own has no entry in a vtable, and no
    /// generic code calls it on a trait object.
    pub(super) fn vtable_record(
        &self,
        bound: &Proof,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        match bound.trait_ref.trait_id {
            TraitId::User(_) => self.forwarding_record(&bound.trait_ref, steps, span),
            TraitId::Std(StdTrait::Fmt(_)) => self.fmt_record_for_bound(bound, span),
            TraitId::Std(StdTrait::Error) => Some(self.error_vtable_record(bound)),
            TraitId::Std(StdTrait::Future) => self.forwarding_poll(bound, steps, span),
            // An iterator object is the runtime's iterator, whose records it has itself.
            TraitId::Std(StdTrait::Iterator) => self.iterator_record(bound, span),
            TraitId::Std(StdTrait::DoubleEndedIterator) => self.iterator_extension_record(
                bound,
                IteratorRecordMethod::NextBack,
                IterMethod::NextBack,
                span,
            ),
            TraitId::Std(StdTrait::ExactSizeIterator) => self.iterator_extension_record(
                bound,
                IteratorRecordMethod::Len,
                IterMethod::Len,
                span,
            ),
            TraitId::Std(StdTrait::IoWrite) => Some(self.io_write_vtable_record(bound)),
            TraitId::Std(StdTrait::IoRead | StdTrait::BufRead | StdTrait::Seek) => {
                self.io_read_vtable_record(bound)
            }
            TraitId::Std(StdTrait::FmtWrite) => Some(self.fmt_write_vtable_record(bound)),
            TraitId::Std(StdTrait::View(view)) => self.forwarding_unary(
                bound,
                TraitMethod::of_view(view),
                view.mutable(),
                steps,
                span,
            ),
            TraitId::Std(StdTrait::ToString) => {
                self.forwarding_unary(bound, TraitMethod::ToString, false, steps, span)
            }
            TraitId::Std(StdTrait::PartialEq) => {
                self.forwarding_object(bound, DynRecord::ObjectPartialEq, false, steps, span)
            }
            TraitId::Std(StdTrait::PartialOrd) => {
                self.forwarding_object(bound, DynRecord::ObjectPartialOrd, false, steps, span)
            }
            TraitId::Std(StdTrait::Deref) => {
                self.forwarding_object(bound, DynRecord::ObjectDeref, false, steps, span)
            }
            TraitId::Std(StdTrait::DerefMut) => {
                self.forwarding_object(bound, DynRecord::ObjectDerefMut, true, steps, span)
            }
            TraitId::Std(StdTrait::Index) => {
                self.forwarding_object(bound, DynRecord::ObjectIndex, false, steps, span)
            }
            TraitId::Std(StdTrait::IndexMut) => {
                self.forwarding_object(bound, DynRecord::ObjectIndexMut, true, steps, span)
            }
            TraitId::Std(StdTrait::Assign(op)) => match TraitMethod::of_assign(op) {
                Some(method) => self.forwarding_assign(bound, method, steps, span),
                None => {
                    self.error(span, "rydshift: a compound assignment's object of an operator that assigns nothing");
                    None
                }
            },
            TraitId::Std(StdTrait::Any) => self.any_vtable_record(bound, steps, span),
            TraitId::Std(StdTrait::Binary(op)) => match TraitMethod::of_binary(op) {
                Some(method) => Some(self.unmoved_record(method)),
                None => {
                    self.error(
                        span,
                        "rydshift: an operator's object of an operator no trait overloads",
                    );
                    None
                }
            },
            TraitId::Std(StdTrait::Unary(op)) => {
                Some(self.unmoved_record(TraitMethod::of_unary(op)))
            }
            TraitId::Std(StdTrait::Hasher) => {
                self.forwarding_object(bound, DynRecord::ObjectHasher, true, steps, span)
            }
            TraitId::Std(StdTrait::BuildHasher) => {
                self.forwarding_object(bound, DynRecord::ObjectBuildHasher, false, steps, span)
            }
            // `report`, `into_iter` and an index's methods take the value by value, which Rust
            // never does of an unsized one.
            TraitId::Std(StdTrait::Termination) => Some(self.never_called_record(
                &[TraitMethod::Report],
                "rydshift: a trait object's `report`, which Rust cannot call on an unsized value",
            )),
            TraitId::Std(StdTrait::IntoIterator) => Some(self.never_called_record(
                &[TraitMethod::IntoIter],
                "rydshift: a trait object's `into_iter`, which Rust cannot call on an unsized value",
            )),
            TraitId::Std(StdTrait::SliceIndex) => self.slice_index_object_record(bound, span),
            // A callable's object is a function, and of every other trait no object reaches
            // generic code through a vtable: it is a marker, which hands nothing on, or rustc
            // rejects its object (E0038), as it needs `Self: Sized`, names `Self` or has generic
            // methods.
            TraitId::Std(
                StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Clone
                | StdTrait::Copy
                | StdTrait::Eq
                | StdTrait::Ord
                | StdTrait::Hash
                | StdTrait::Default
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::From
                | StdTrait::FromStr
                | StdTrait::TryFrom
                | StdTrait::Into
                | StdTrait::TryInto
                | StdTrait::FromIterator
                | StdTrait::Drop
                | StdTrait::Try
                | StdTrait::FromResidual
                | StdTrait::Residual
                | StdTrait::Destruct
                | StdTrait::Send
                | StdTrait::Sync
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::ToOwned
                | StdTrait::Sum
                | StdTrait::Product
                | StdTrait::Extend
                | StdTrait::RangeBounds
                | StdTrait::AtomicPrimitive,
            ) => {
                self.error(
                    span,
                    "rydshift: a vtable record of a trait no trait object reaches generic code by",
                );
                None
            }
        }
    }

    /// `{ typeId, typeIdOf }` of `Any` of a trait object: the identity of the object's type,
    /// which the proof carries last, and of an object that of the value it was made of, which the
    /// vtable it carries holds, of the trait at `steps` from its own.
    fn any_vtable_record(
        &self,
        bound: &Proof,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let js = &self.js;
        let Some(identity) = bound.nested.last() else {
            self.error(
                span,
                "rydshift: a trait object's `Any` without the identity of the object's type",
            );
            return None;
        };
        let identity = self.type_identity(identity, span)?;
        let object = RecordParameter::Value.as_str();
        let mut holder = js.member(js.ident(object), DynField::Vtable.as_str());
        if let Some(step) = steps.last() {
            holder = js.member(holder, &self.vtable_member(*step, span)?);
        }
        let of = js.arrow_expr(
            vec![JsParam {
                name: object.to_string(),
                ty: Some(self.compile_type(&bound.trait_ref.self_ty)),
                optional: false,
            }],
            js.member(holder, AnyMember::TypeId.as_str()),
        );
        Some(js.object([
            (AnyMember::TypeId.as_str().to_string(), identity),
            (AnyMember::TypeIdOf.as_str().to_string(), of),
        ]))
    }
}
