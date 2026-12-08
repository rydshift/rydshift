//! Trait records and runtime dictionaries.

pub(crate) mod c_strs;
mod clones;
pub(crate) mod conversions;
mod defaults;
pub(crate) mod env;
mod factories;
pub(crate) mod fixed;
pub(crate) mod held;
mod implied;
mod io_reads;
mod io_writes;
mod iterator_defaults;
pub(crate) mod knots;
pub(crate) mod members;
mod net;
pub(crate) mod operators;
mod own;
pub(crate) mod paths;
mod proc_macros;
mod references;
mod shared;
pub(crate) mod slice_index;
mod standard;
pub(crate) mod supertraits;
mod termination;
mod tries;
mod vtables;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{EqCapability, Proof, ProofSource, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, IntType, StdAssociatedType, Ty, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::{IterMethod, IteratorRecordMethod};
use super::super::runtime::records::{HasherForwarding, RefRecordMethod};
use super::super::runtime::trait_records::{TraitMethod, TraitRecordMember};
use members::runtime_bound;

impl<'a> TsCodegen<'_, 'a> {
    /// The record `bound` proves. It is the program's own wherever it is handed, so its members
    /// hold their integers as the program does.
    pub(crate) fn trait_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        self.as_program(|| self.knotted_record(bound, span))
    }

    fn handed_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        // A buffer of vectored io is written, cloned and copied as the byte slice it views.
        if matches!(bound.source, ProofSource::Standard)
            && let Type::Std(StdType::IoSlice | StdType::IoSliceMut, _) = bound.trait_ref.self_ty
        {
            return self.handed_record(&viewed_bytes(bound.trait_ref.trait_id), span);
        }
        let mut record = self.proved_record(bound, span)?;
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator) {
            record = self.borrowed_local_iterator(bound, record);
        }
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::PartialEq) {
            record = match bound.eq {
                EqCapability::Yes => {
                    // The program's `Eq` that writes its own method hands it beside.
                    let asserted = match &bound.asserted {
                        Some(asserted) => Some((
                            TraitMethod::AssertReceiverIsTotalEq.as_str().to_string(),
                            self.js.member(
                                self.handed_record(asserted, span)?,
                                TraitMethod::AssertReceiverIsTotalEq.as_str(),
                            ),
                        )),
                        None => None,
                    };
                    self.js.object_with_spread(
                        record,
                        std::iter::once(("isEq".to_string(), self.js.bool(true))).chain(asserted),
                    )
                }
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
                return self.supertrait_record(
                    self.js.ident(&dictionary.name),
                    dictionary.trait_id,
                    supertraits,
                    span,
                );
            }
            ProofSource::AssociatedTypeBound {
                ref source,
                ref associated,
                bound_index,
                ref supertraits,
                ref own,
                layouts,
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
                    // What a residual's family goes on with is a `Try`, whose record it keeps.
                    TraitId::Std(StdTrait::Residual) => {
                        *associated == AssociatedTypeId::Std(StdAssociatedType::TryType)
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
                    match self.implied_bound(source, associated, bound_index, supertraits) {
                        Some(implied) => (implied, &[][..]),
                        None => (bound_index, &supertraits[..]),
                    };
                let Some(member) = self.associated_bound_member_name(associated, bound_index)
                else {
                    self.error(span, "rydshift: associated type bound has no output name");
                    return None;
                };
                let record = self.js.member(self.trait_record(source, span)?, &member);
                let record =
                    self.own_records_handed(source, (associated, own, layouts), record, span)?;
                if supertraits.is_empty() {
                    return Some(record);
                }
                let Some(from) = self.associated_bound_trait(source, associated, bound_index)
                else {
                    self.error(span, "rydshift: this associated type bound is not declared");
                    return None;
                };
                return self.supertrait_record(record, from, supertraits, span);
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
                arguments.extend(self.site_codecs(bound.layouts, span));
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
                    match self.factory_type_arguments(symbol, bound) {
                        Some(types) => self.js.call_typed(record, types, arguments),
                        None => self.js.call(record, arguments),
                    }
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
            | ProofSource::Platform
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
        // A reference's record is its referent's, but an iterator's, whose `&mut I` forwards less,
        // and an error's, whose `description` is the trait's default (`error_record`).
        if !declared_reference_view
            && !matches!(
                bound.trait_ref.trait_id,
                TraitId::Std(StdTrait::Iterator | StdTrait::Error)
            )
            && let Type::Reference { mutable, pointee } = &bound.trait_ref.self_ty
            && let [nested] = bound.nested.as_ref()
            && nested.trait_ref.trait_id == bound.trait_ref.trait_id
            && nested.trait_ref.self_ty == **pointee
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
                pointee: Ty::new(inner.clone()),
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
        // An `Rc` or an `Arc` of a `CStr` holds an empty one.
        if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Default)
            && let Type::Std(StdType::Rc, held) = &bound.trait_ref.self_ty
            && let Some(inner @ Type::Std(StdType::CStr(CStrType::CStr), _)) = held.first()
        {
            return Some(self.js.call_typed(
                self.runtime_member(RuntimeValue::Rc, TraitRecordMember::Default.as_str()),
                vec![self.compile_type(inner)],
                [self.runtime_member(RuntimeValue::CStr, TraitRecordMember::Default.as_str())],
            ));
        }
        let member = match bound.trait_ref.trait_id {
            // A hasher of the runtime's is its own record, which an object made of it holds.
            TraitId::Std(StdTrait::Hasher)
                if matches!(
                    bound.trait_ref.self_ty,
                    Type::Std(StdType::DefaultHasher, _)
                ) =>
            {
                return Some(
                    self.runtime_member(RuntimeValue::Hasher, HasherForwarding::Record.as_str()),
                );
            }
            TraitId::Std(StdTrait::Fmt(_)) => return self.fmt_record_for_bound(bound, span),
            TraitId::Std(StdTrait::Termination) => return self.termination_record(bound, span),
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
            TraitId::Std(StdTrait::From) => return self.record_of_from(bound, span),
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
            TraitId::Std(StdTrait::Try | StdTrait::FromResidual | StdTrait::Residual) => {
                return self.try_record(bound, span);
            }
            TraitId::Std(StdTrait::View(view)) => return self.view_record(bound, view, span),
            TraitId::Std(trait_id @ (StdTrait::Deref | StdTrait::DerefMut)) => {
                return self.deref_record(bound, trait_id, span);
            }
            TraitId::Std(StdTrait::SliceIndex) => return self.slice_index_record(bound, span),
            TraitId::Std(StdTrait::IndexMut) => return self.index_record(bound, true, span),
            TraitId::Std(StdTrait::Index) => return self.index_record(bound, false, span),
            TraitId::Std(StdTrait::ToString) => return self.text_record(bound, span),
            TraitId::Std(StdTrait::ToOwned) => return self.owned_record(bound, span),
            TraitId::Std(StdTrait::DoubleEndedIterator) => {
                return self.iterator_extension_record(
                    bound,
                    IteratorRecordMethod::NextBack,
                    IterMethod::NextBack,
                    span,
                );
            }
            TraitId::Std(StdTrait::Sum | StdTrait::Product) => {
                return self.accumulated_record(bound, span);
            }
            TraitId::Std(StdTrait::Extend) => return self.extension_record(bound, span),
            TraitId::Std(StdTrait::RangeBounds) => return self.range_bounds_record(bound, span),
            TraitId::Std(StdTrait::FromIterator) => return self.collection_record(bound, span),
            TraitId::Std(StdTrait::Any) => return self.any_record(bound, span),
            TraitId::Std(StdTrait::ExactSizeIterator) => {
                return self.iterator_extension_record(
                    bound,
                    IteratorRecordMethod::Len,
                    IterMethod::Len,
                    span,
                );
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
}

/// The standard library's proof of `trait_id` for `&[u8]`, standing on its proofs for `[u8]` and
/// `u8`: what a buffer of vectored io's is, as the slice of bytes it views.
pub(crate) fn viewed_bytes(trait_id: TraitId) -> Proof {
    let byte = Type::Int(IntType::U8);
    let proved = |self_ty: Type, nested: Vec<Proof>| {
        Proof::standard(
            TraitRef {
                trait_id,
                self_ty,
                arguments: Vec::new(),
            },
            nested,
        )
    };
    let element = proved(byte.clone(), Vec::new());
    let slice = proved(Type::Slice(Ty::new(byte.clone())), vec![element]);
    proved(
        Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Slice(Ty::new(byte))),
        },
        vec![slice],
    )
}
