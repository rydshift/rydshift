//! Trait records and runtime dictionaries.

mod clones;
mod conversions;
pub(crate) mod fixed;
pub(crate) mod members;
mod operators;
mod vtables;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::{IterMethod, IteratorRecordMethod};
use super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::runtime::records::{RecordParameter, RefRecordMethod};
use members::runtime_bound;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a reference to `pointee`, given the record of `pointee`. A shared borrow
    /// is the value it refers to. A mutable borrow of a value-like type is a reference object,
    /// which the record has to be read through.
    pub(crate) fn record_of_reference(
        &self,
        mutable: bool,
        pointee: &Type,
        bound: &Proof,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        // A comparison through a borrow calls the value's at the borrow's site in the library,
        // which an impl that tracks its caller reports.
        let trait_id = bound.trait_ref.trait_id;
        let equality = trait_id == TraitId::Std(StdTrait::PartialEq);
        let through = if equality || trait_id == TraitId::Std(StdTrait::PartialOrd) {
            Some(match (mutable, equality) {
                (false, true) => RefRecordMethod::SharedPartialEq,
                (false, false) => RefRecordMethod::SharedPartialOrd,
                (true, true) => RefRecordMethod::PartialEq,
                (true, false) => RefRecordMethod::PartialOrd,
            })
        } else {
            (mutable && self.reference_is_boxed(pointee))
                .then(|| RefRecordMethod::of(trait_id))
                .flatten()
        };
        match through {
            Some(method) => self.js.call(
                self.runtime_member(RuntimeValue::RefRecord, method.as_str()),
                [record],
            ),
            None => record,
        }
    }

    pub(crate) fn trait_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let record = self.proved_record(bound, span)?;
        // A future the runtime made yields its first type argument, and its record carries
        // the glue of that value.
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Future)
            && matches!(bound.source, ProofSource::Standard | ProofSource::Builtin)
            && let Type::Std(StdType::Future, arguments) = bound.trait_ref.self_ty.peel_references()
            && let Some(glue) = arguments
                .first()
                .and_then(|output| self.drop_function(output))
            && let Some(member) =
                self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Output))
        {
            return Some(self.js.object_with_spread(record, [(member, glue)]));
        }
        Some(record)
    }

    fn proved_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        match bound.source {
            ProofSource::EnclosingBound {
                index,
                ref supertraits,
            } => {
                let dictionaries = self.proof_dictionaries.borrow();
                let Some(dictionary) = dictionaries.get(&index) else {
                    self.error(span, "rydshift: enclosing trait proof was not emitted");
                    return None;
                };
                return self.supertrait_record(self.js.ident(&dictionary.name), supertraits, span);
            }
            ProofSource::AssociatedTypeBound {
                ref source,
                ref associated,
                bound_index,
                ref supertraits,
            } => {
                let declared = match source.trait_ref.trait_id {
                    // What `into_iter` makes is an iterator, whose record the dictionary keeps.
                    TraitId::Std(StdTrait::IntoIterator) => {
                        *associated == AssociatedTypeId::Std(StdAssociatedType::IntoIter)
                            && bound_index == 0
                    }
                    TraitId::Std(_) => false,
                    TraitId::User(_) => self
                        .index
                        .user_trait(source.trait_ref.trait_id)
                        .and_then(|declaration| {
                            declaration
                                .associated_types
                                .iter()
                                .find(|declared| declared.id == *associated)
                        })
                        .is_some_and(|declared| declared.bounds.get(bound_index).is_some()),
                };
                if !declared {
                    self.error(span, "rydshift: this associated type bound is not declared");
                    return None;
                }
                let Some(member) = self.associated_bound_member_name(associated, bound_index)
                else {
                    self.error(span, "rydshift: associated type bound has no output name");
                    return None;
                };
                let record = self.js.member(self.trait_record(source, span)?, &member);
                return self.supertrait_record(record, supertraits, span);
            }
            ProofSource::Vtable { ref supertraits } => {
                return self.vtable_record(bound, supertraits, span);
            }
            ProofSource::Local(symbol) => {
                let mut arguments: Vec<_> = bound
                    .const_arguments
                    .iter()
                    .map(|argument| self.const_argument(argument, span))
                    .collect();
                for proof in bound
                    .nested
                    .iter()
                    .filter(|proof| runtime_bound(proof.trait_ref.trait_id))
                {
                    arguments.push(self.trait_record(proof, span)?);
                }
                if matches!(bound.trait_ref.trait_id, TraitId::User(_)) {
                    for proof in bound
                        .supertraits
                        .iter()
                        .filter(|proof| runtime_bound(proof.trait_ref.trait_id))
                    {
                        arguments.push(self.trait_record(proof, span)?);
                    }
                }
                arguments.extend(self.site_layouts(bound.layouts, span));
                if let Some(implementation) = self.index.implementation_of(symbol) {
                    arguments.extend(self.glue_arguments(
                        None,
                        &implementation.generics,
                        &bound.type_arguments,
                    ));
                }
                let record = self.symbol(symbol, span);
                let factory = !bound.type_arguments.is_empty() || !arguments.is_empty();
                // A factory that declares the associated types its bounds name leaves its type
                // arguments to be inferred, as a generic function's call does.
                let inferred = self
                    .index
                    .implementation_of(symbol)
                    .is_some_and(|implementation| {
                        !self
                            .bound_projections(None, &implementation.generics)
                            .is_empty()
                    });
                return Some(if !factory {
                    record
                } else if inferred {
                    self.js.call(record, arguments)
                } else {
                    // After its own type arguments, the types of the associated types the type it
                    // is for names, which its factory declares.
                    let projected = self
                        .index
                        .implementation_of(symbol)
                        .map(|implementation| {
                            self.factory_projections(implementation, &bound.trait_ref.self_ty)
                        })
                        .unwrap_or_default();
                    self.js.call_typed(
                        record,
                        bound
                            .type_arguments
                            .iter()
                            .chain(&projected)
                            .map(|ty| self.compile_type(ty))
                            .collect(),
                        arguments,
                    )
                });
            }
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => {}
        }
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
            && let Some(record) = self.runtime_clone_record(bound, span)
        {
            return record;
        }
        // A clone of a shared borrow is the borrow, whatever it refers to.
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
            && matches!(
                bound.trait_ref.self_ty,
                Type::Reference { mutable: false, .. }
            )
        {
            return Some(self.js.call_typed(
                self.runtime_member(
                    RuntimeValue::RefRecord,
                    RefRecordMethod::CloneShared.as_str(),
                ),
                vec![self.compile_type(&bound.trait_ref.self_ty)],
                [],
            ));
        }
        if let Type::Reference { mutable, pointee } = &bound.trait_ref.self_ty
            && let [nested] = bound.nested.as_slice()
            && nested.trait_ref.trait_id == bound.trait_ref.trait_id
        {
            let record = self.trait_record(nested, span)?;
            return Some(self.record_of_reference(*mutable, pointee, bound, record));
        }
        if let Some(record) = self.operator_record(bound) {
            return Some(record);
        }
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Default)
            && matches!(
                bound.trait_ref.self_ty,
                Type::Reference { ref pointee, .. }
                    if matches!(pointee.peel_references(), Type::Str | Type::Slice(_))
            )
        {
            let value = self.default_value(&bound.trait_ref.self_ty, span);
            return Some(self.js.object([(
                TraitMethod::Default.as_str().to_string(),
                self.js.arrow_expr(Vec::new(), value),
            )]));
        }
        let member = match bound.trait_ref.trait_id {
            TraitId::Std(StdTrait::Fmt(_)) => return self.fmt_record_for_bound(bound, span),
            TraitId::Std(StdTrait::FmtWrite) => TraitRecordMember::FmtWrite,
            TraitId::Std(StdTrait::Clone | StdTrait::Copy) => TraitRecordMember::Clone,
            TraitId::Std(StdTrait::PartialEq) => TraitRecordMember::PartialEq,
            TraitId::Std(StdTrait::PartialOrd) => TraitRecordMember::PartialOrd,
            TraitId::Std(StdTrait::Ord) => TraitRecordMember::Ord,
            TraitId::Std(StdTrait::Hash) => TraitRecordMember::Hash,
            TraitId::Std(StdTrait::BuildHasher) => TraitRecordMember::BuildHasher,
            TraitId::Std(StdTrait::Default) => TraitRecordMember::Default,
            TraitId::Std(StdTrait::From) => {
                if let Type::Std(StdType::Box, arguments) = &bound.trait_ref.self_ty
                    && let Some(Type::TraitObject(object)) = arguments.first()
                {
                    let trait_id = &object.trait_id;
                    let parameter = RecordParameter::Value.as_str();
                    let source = bound.trait_ref.arguments.first();
                    let from_text = matches!(
                        source.map(Type::peel_references),
                        Some(Type::Str | Type::Std(StdType::String, _))
                    );
                    let converted = if from_text {
                        self.text_error(self.js.ident(parameter))
                    } else {
                        let Some(proof) = bound
                            .nested
                            .iter()
                            .find(|proof| proof.trait_ref.trait_id == *trait_id)
                        else {
                            self.error(
                                span,
                                "rydshift: `?` conversion to a trait object lacks its implementation proof",
                            );
                            return None;
                        };
                        // The box owns the value it is made from.
                        self.trait_object(self.js.ident(parameter), *trait_id, proof, source, span)
                    };
                    let parameter_ty = bound
                        .trait_ref
                        .arguments
                        .first()
                        .map_or_else(|| self.js.ty_unknown(), |ty| self.compile_type(ty));
                    return Some(self.js.object([(
                        TraitMethod::From.as_str().to_string(),
                        self.js.arrow_expr(
                            vec![JsParam {
                                name: parameter.to_string(),
                                ty: Some(parameter_ty),
                                optional: false,
                            }],
                            converted,
                        ),
                    )]));
                }
                let parameter = RecordParameter::Value.as_str();
                let Some(source) = bound.trait_ref.arguments.first() else {
                    self.error(
                        span,
                        "rydshift: a `From` proof without the type it converts",
                    );
                    return None;
                };
                let converted = self.converted(
                    self.js.ident(parameter),
                    source,
                    &bound.trait_ref.self_ty,
                    span,
                );
                return Some(self.js.object([(
                    TraitMethod::From.as_str().to_string(),
                    self.js.arrow_expr(
                        vec![JsParam {
                            name: parameter.to_string(),
                            ty: Some(self.compile_type(source)),
                            optional: false,
                        }],
                        converted,
                    ),
                )]));
            }
            TraitId::Std(StdTrait::Into) => return self.conversion_record(bound, span),
            TraitId::Std(StdTrait::TryFrom) => return self.try_from_record(bound, span),
            TraitId::Std(StdTrait::TryInto) => return self.try_into_record(bound, span),
            TraitId::Std(StdTrait::FromStr) => TraitRecordMember::FromStr,
            TraitId::Std(StdTrait::Future) => TraitRecordMember::Future,
            TraitId::Std(StdTrait::Iterator) => return self.iterator_record(bound, span),
            TraitId::Std(StdTrait::IntoIterator) => {
                return self.iterable_record(bound, span);
            }
            TraitId::Std(StdTrait::Error) => return self.error_record(bound, span),
            TraitId::Std(StdTrait::View(view)) => return self.view_record(bound, view, span),
            TraitId::Std(trait_id @ (StdTrait::Deref | StdTrait::DerefMut)) => {
                return self.deref_record(bound, trait_id, span);
            }
            TraitId::Std(StdTrait::IndexMut) => return self.index_record(bound, true, span),
            TraitId::Std(StdTrait::Index) => return self.index_record(bound, false, span),
            TraitId::Std(StdTrait::ToString) => return self.text_record(bound, span),
            TraitId::Std(StdTrait::ToOwned) => return self.owned_record(bound, span),
            TraitId::Std(StdTrait::DoubleEndedIterator) => {
                return Some(self.iterator_extension_record(
                    bound,
                    IteratorRecordMethod::NextBack,
                    IterMethod::NextBack,
                ));
            }
            TraitId::Std(StdTrait::Sum | StdTrait::Product) => {
                return self.accumulated_record(bound, span);
            }
            TraitId::Std(StdTrait::Extend) => return self.extension_record(bound, span),
            TraitId::Std(StdTrait::RangeBounds) => return self.range_bounds_record(bound, span),
            TraitId::Std(StdTrait::FromIterator) => return self.collection_record(bound, span),
            TraitId::Std(StdTrait::Any) => return self.any_record(bound, span),
            TraitId::Std(StdTrait::ExactSizeIterator) => {
                return Some(self.iterator_extension_record(
                    bound,
                    IteratorRecordMethod::Len,
                    IterMethod::Len,
                ));
            }
            TraitId::Std(
                StdTrait::Eq
                | StdTrait::Hasher
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Send
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Sync
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::AtomicPrimitive
                | StdTrait::Binary(_)
                | StdTrait::Assign(_)
                | StdTrait::Unary(_)
                | StdTrait::Drop
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Destruct,
            ) => {
                self.error(span, "rydshift: this trait record is not generated");
                return None;
            }
            TraitId::User(_) => {
                self.error(span, "rydshift: this local trait impl is unavailable");
                return None;
            }
        };
        // A clone of a shared pointer shares its value, so the record takes none for it.
        if member == TraitRecordMember::Clone
            && let Type::Std(StdType::Rc, arguments) = bound.trait_ref.self_ty.peel_references()
        {
            return Some(
                self.js.call_typed(
                    self.runtime_member(RuntimeValue::Rc, member.as_str()),
                    arguments
                        .iter()
                        .map(|argument| self.compile_type(argument))
                        .collect(),
                    [],
                ),
            );
        }
        // A pin, as the pointer it holds, is the future that pointer leads to: `Pin<P>` and a box
        // are what they hold, so the record is the future's own.
        if member == TraitRecordMember::Future
            && matches!(
                bound.trait_ref.self_ty.peel_references(),
                Type::Std(StdType::Pin, _)
            )
            && let Some(future) = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::Future))
        {
            return self.trait_record(future, span);
        }
        if let Some(record) = self.nested_std_record(bound, member, span) {
            return Some(record);
        }
        if member == TraitRecordMember::Default {
            let namespace = match bound.trait_ref.self_ty.peel_references() {
                Type::Std(StdType::Vec, _) => Some(RuntimeValue::Vec),
                Type::Std(StdType::Option, _) => Some(RuntimeValue::Option),
                Type::Unit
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
                | Type::Host(_)
                | Type::Adt(_, _)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. } => None,
            };
            if let (Some(namespace), Type::Std(_, arguments)) =
                (namespace, bound.trait_ref.self_ty.peel_references())
            {
                return Some(
                    self.js.call_typed(
                        self.runtime_member(namespace, TraitRecordMember::Default.as_str()),
                        arguments
                            .iter()
                            .map(|argument| self.compile_type(argument))
                            .collect(),
                        [],
                    ),
                );
            }
        }
        if let Some(record) = self.fixed_trait_record(member, &bound.trait_ref.self_ty) {
            return Some(record);
        }
        self.error(
            span,
            "rydshift: selected standard trait proof has no runtime record",
        );
        None
    }

    fn supertrait_record(
        &self,
        record: JsExpression<'a>,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let mut record = record;
        for step in steps {
            record = self
                .js
                .member(record, &self.trait_record_member(*step, span)?);
        }
        Some(record)
    }
}
