//! Trait records and runtime dictionaries.

mod clones;
mod conversions;
mod defaults;
pub(crate) mod fixed;
mod implied;
mod io_reads;
mod io_writes;
pub(crate) mod members;
mod operators;
mod references;
mod standard;
mod vtables;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{EqCapability, Proof, ProofSource, TraitId};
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
    /// The record `bound` proves. It is the program's own wherever it is handed, so its members
    /// hold their integers as the program does.
    pub(crate) fn trait_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        self.as_program(|| self.handed_record(bound, span))
    }

    fn handed_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let mut record = self.proved_record(bound, span)?;
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator) {
            record = self.borrowed_local_iterator(bound, record);
        }
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq) {
            record = match bound.eq {
                EqCapability::Yes => self
                    .js
                    .object_with_spread(record, [("isEq".to_string(), self.js.bool(true))]),
                EqCapability::No => self
                    .js
                    .object_with_spread(record, [("isEq".to_string(), self.js.bool(false))]),
                EqCapability::Handed => record,
            };
        }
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
                    TraitId::Std(StdTrait::ToOwned) => {
                        *associated == AssociatedTypeId::Std(StdAssociatedType::Owned)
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
                // The bounds an associated type is declared with are each the record's own, the
                // standard library's supertraits they imply among them: one of those is its own
                // member, not a member of the bound that implies it.
                let (bound_index, supertraits) =
                    match self.implied_bound(source, associated, supertraits) {
                        Some(implied) => (implied, &[][..]),
                        None => (bound_index, &supertraits[..]),
                    };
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
        // The compiler's own `Copy` of a closure makes it again as its clone does: what it holds
        // is `Copy`, so a clone of each is a copy.
        let copied_closure = bound.trait_ref.trait_id == TraitId::Std(StdTrait::Copy)
            && matches!(bound.trait_ref.self_ty, Type::Function { .. });
        if (bound.trait_ref.trait_id == TraitId::Std(StdTrait::Clone) || copied_closure)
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
        let declared_reference_view =
            matches!(bound.trait_ref.trait_id, TraitId::Std(StdTrait::View(_)))
                && matches!(
                    bound
                        .declared_trait_ref
                        .as_ref()
                        .map(|declared| &declared.self_ty),
                    Some(Type::Reference { .. })
                );
        // A reference's record is its referent's, but an iterator's, whose `&mut I` forwards less.
        if !declared_reference_view
            && bound.trait_ref.trait_id != TraitId::Std(StdTrait::Iterator)
            && let Type::Reference { mutable, pointee } = &bound.trait_ref.self_ty
            && let [nested] = bound.nested.as_ref()
            && nested.trait_ref.trait_id == bound.trait_ref.trait_id
        {
            let record = self.trait_record(nested, span)?;
            let record = self.record_of_reference(*mutable, pointee, bound, record);
            return Some(self.unspecialized_display(bound, record));
        }
        if let Some(record) = self.operator_record(bound, span) {
            return Some(record);
        }
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Default)
            && let Some(value) = self.empty_default(&bound.trait_ref.self_ty, span)
        {
            return Some(self.js.object([(
                TraitMethod::Default.as_str().to_string(),
                self.js.arrow_expr(Vec::new(), value),
            )]));
        }
        // An `Rc` of a `str` or a slice holds an empty one, which no bound of it makes.
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Default)
            && let Type::Std(StdType::Rc, held) = &bound.trait_ref.self_ty
            && let Some(inner @ (Type::Str | Type::Slice(_))) = held.first()
        {
            let borrowed = Type::Reference {
                mutable: false,
                pointee: Box::new(inner.clone()),
            };
            let empty = self.js.object([(
                TraitMethod::Default.as_str().to_string(),
                self.js
                    .arrow_expr(Vec::new(), self.default_value(&borrowed, span)),
            )]);
            return Some(self.js.call_typed(
                self.runtime_member(RuntimeValue::Rc, TraitRecordMember::Default.as_str()),
                vec![self.compile_type(inner)],
                [empty],
            ));
        }
        let member = match bound.trait_ref.trait_id {
            TraitId::Std(StdTrait::Fmt(_)) => return self.fmt_record_for_bound(bound, span),
            TraitId::Std(StdTrait::FmtWrite) => TraitRecordMember::FmtWrite,
            TraitId::Std(StdTrait::IoWrite) => return self.io_write_record(bound, span),
            TraitId::Std(StdTrait::IoRead | StdTrait::BufRead | StdTrait::Seek) => {
                return self.io_read_record(bound, span);
            }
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
                        self.text_error(self.text_of(
                            self.js.ident(parameter),
                            source.map_or(&Type::Str, Type::peel_references),
                        ))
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
                        self.trait_object(
                            self.js.ident(parameter),
                            *trait_id,
                            proof,
                            bound.layouts,
                            source,
                            span,
                        )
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
                    std::slice::from_ref(bound),
                    bound.layouts,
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
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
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
                | StdTrait::Try
                | StdTrait::FromResidual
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
        self.standard_type_record(bound, member, span)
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
