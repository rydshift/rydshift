//! What an iterator method is handed that the runtime has to make an `Iter` of first.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::option_result::OptionResultMethod;
use super::super::runtime::trait_records::IteratorSupertrait;
use rydshift_ir::symbol::SpanId;

impl<'a> TsCodegen<'_, 'a> {
    /// What a trait object reaches through its vtable of `records`, the records of its value's
    /// impls: `Iterator`'s, then the double-ended or exact-size one its trait has.
    pub(crate) fn object_members(&self, records: Vec<JsExpression<'a>>) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Iter, IteratorMethod::ObjectMembers.as_str()),
            records,
        )
    }

    /// The proof of `Iterator` of `ty`, an iterator of the program's, among `impls`.
    pub(super) fn program_iterator<'p>(&self, impls: &'p [Proof], ty: &Type) -> Option<&'p Proof> {
        let held = unboxed(ty.peel_references());
        impls.iter().find_map(|bound| {
            if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                && (bound.trait_ref.self_ty == *held
                    || matches!(
                        (&bound.source, held),
                        (ProofSource::Vtable { .. }, Type::TraitObject(_))
                    ))
            {
                Some(bound)
            } else {
                self.program_iterator(&bound.supertraits, ty)
                    .or_else(|| self.program_iterator(&bound.nested, ty))
            }
        })
    }

    /// `receiver`, an iterator of type `ty`, as the runtime steps it: one of the program's, or one
    /// a bound names, wrapped by its record, which what it is beside an iterator joins, a
    /// double-ended or an exact-size one, so whatever wraps it steps it from the back and asks
    /// its length. An iterator taken by value is dropped by what wraps it.
    pub(crate) fn stepped_iterator(
        &self,
        receiver: JsExpression<'a>,
        ty: &Type,
        impls: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some((iterated, _)) = self
            .dyn_tail(ty)
            .filter(|(object, _)| object.iterator_item().is_some())
        {
            // A `&mut` of the pair, or the pair a `DerefMut` reached through one, may be a
            // reference object to the place that holds it.
            let held_ty = if let Type::Reference {
                mutable: true,
                pointee,
            } = ty
            {
                pointee.as_ref()
            } else {
                ty
            };
            let receiver = self.js.call(self.runtime(RuntimeValue::Deref), [receiver]);
            let object = self.spill("dyn", receiver, held_ty);
            let vtable = || {
                self.js
                    .member(self.js.ident(&object), DynField::Vtable.as_str())
            };
            // A double-ended or exact-size object's own methods are its principal's record's,
            // beside `Iterator`'s: of each, what the vtable reaches.
            let principal = if let Type::TraitObject(object) = &iterated {
                Some(object.trait_id)
            } else {
                None
            };
            let extension = match principal {
                Some(TraitId::Std(StdTrait::DoubleEndedIterator)) => {
                    Some(IteratorSupertrait::DoubleEnded)
                }
                Some(TraitId::Std(StdTrait::ExactSizeIterator)) => {
                    Some(IteratorSupertrait::ExactSize)
                }
                Some(TraitId::Std(_) | TraitId::User(_)) | None => None,
            };
            let mut records = vec![
                self.js
                    .member(vtable(), IteratorSupertrait::Iterator.as_str()),
            ];
            records.extend(extension.map(|principal| self.js.member(vtable(), principal.as_str())));
            let record = self.object_members(records);
            let record = match iterated_item(&iterated) {
                Some(item) => self.items_as_held(record, None, item, span),
                None => record,
            };
            // Stepping takes the iterator by `&mut`, and is handed a place of it.
            let data = self.object_place(self.js.ident(&object));
            return self.js.call(
                self.runtime_member(
                    RuntimeValue::Iter,
                    IteratorMethod::from_record(self.program.integers).as_str(),
                ),
                [data, record],
            );
        }
        // An object of the crate's, behind references or in a box, which a box steps as the
        // object, is stepped by the records of its iterator supertraits its vtable holds.
        let mut held = ty.peel_references();
        while let Type::Std(StdType::Box, inner) = held
            && let Some(inner) = inner.first()
        {
            held = inner.peel_references();
        }
        if let Type::TraitObject(object) = held
            && let TraitId::User(_) = object.trait_id
        {
            let reached = self.iterator_supertraits(object.trait_id, &mut Vec::new());
            let object = self.spill("dyn", receiver, ty);
            let vtable = || {
                self.js
                    .member(self.js.ident(&object), DynField::Vtable.as_str())
            };
            let mut records = vec![
                self.js
                    .member(vtable(), IteratorSupertrait::Iterator.as_str()),
            ];
            // Its double-ended and exact-size records, one extension of both where it has both.
            let extensions: Vec<_> = reached
                .into_iter()
                .map(|supertrait| self.js.member(vtable(), supertrait.as_str()))
                .collect();
            match extensions.len() {
                0 => {}
                1 => records.extend(extensions),
                _ => records.push(self.js.object_of_spreads(extensions)),
            }
            let record = self.object_members(records);
            let record = match iterated_item(held) {
                Some(item) => self.items_as_held(record, None, item, span),
                None => record,
            };
            // Stepping takes the iterator by `&mut`, and is handed a place of it.
            let data = self.object_place(self.js.ident(&object));
            return self.js.call(
                self.runtime_member(
                    RuntimeValue::Iter,
                    IteratorMethod::from_record(self.program.integers).as_str(),
                ),
                [data, record],
            );
        }
        let Some(bound) = self.program_iterator(impls, ty) else {
            return receiver;
        };
        if let ProofSource::Vtable { supertraits, .. } = &bound.source {
            let object = self.spill("dyn", receiver, ty);
            let Some(member) =
                self.vtable_record_of(self.js.ident(&object), bound, supertraits, span)
            else {
                return self.js.undefined();
            };
            let record = self.object_members(vec![member]);
            let record = match iterated_item(&bound.trait_ref.self_ty) {
                Some(item) => self.items_as_held(record, None, item, span),
                None => record,
            };
            // Stepping takes the iterator by `&mut`, and is handed a place of it.
            let data = self.object_place(self.js.ident(&object));
            return self.js.call(
                self.runtime_member(
                    RuntimeValue::Iter,
                    IteratorMethod::from_record(self.program.integers).as_str(),
                ),
                [data, record],
            );
        }
        let Some(record) = self.iterator_record(bound, span) else {
            return receiver;
        };
        let receiver = self.reached_iterator(receiver, ty);
        let extensions: Vec<_> = impls
            .iter()
            .filter(|proof| {
                matches!(
                    proof.trait_ref.trait_id,
                    TraitId::Std(StdTrait::DoubleEndedIterator | StdTrait::ExactSizeIterator)
                ) && proof.trait_ref.self_ty == bound.trait_ref.self_ty
            })
            .filter_map(|proof| {
                let extension = self.trait_record(proof, span)?;
                Some(self.proved_items(extension, bound, span))
            })
            .collect();
        let record = if extensions.is_empty() {
            record
        } else {
            self.js.spread(std::iter::once(record).chain(extensions))
        };
        let glue = self.drop_function(ty);
        let stepped = self.js.call(
            self.runtime_member(
                RuntimeValue::Iter,
                IteratorMethod::from_record(self.program.integers).as_str(),
            ),
            [receiver, record].into_iter().chain(glue),
        );
        // A box is the iterator it holds, which it forwards only what Rust's box forwards.
        if unboxed(ty.peel_references()) == ty.peel_references() {
            stepped
        } else {
            self.js.call(
                self.runtime_member(RuntimeValue::Iter, IteratorMethod::Boxed.as_str()),
                [stepped],
            )
        }
    }

    /// The iterator that `receiver`, of type `ty`, borrows through any number of borrows: what each
    /// place that holds a borrow holds, down to the borrow of the iterator itself.
    fn reached_iterator(&self, receiver: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        if let Type::Reference {
            mutable: true,
            pointee,
        } = ty
            && matches!(**pointee, Type::Reference { mutable: true, .. })
            && self.reference_is_boxed(pointee)
        {
            let held = self.js.call(self.runtime(RuntimeValue::Deref), [receiver]);
            return self.reached_iterator(held, pointee);
        }
        receiver
    }

    /// `value`, of type `ty`, the second `IntoIterator` a method takes, as an `Iter`: an option
    /// or a result of what it holds. A collection and an `Iter` the runtime iterates as they
    /// are, and one of the program's or generic code's is made one where it is handed over
    /// (`made_iterators`).
    pub(super) fn other_iterator(&self, value: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        let js = &self.js;
        let (namespace, parts) = match ty {
            Type::Std(StdType::Option, parts) => (RuntimeValue::Option, parts),
            Type::Std(StdType::Result, parts) => (RuntimeValue::Result, parts),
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
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => return value,
        };
        // What it holds and has not given is dropped with the iterator.
        let mut arguments = vec![value];
        let glue: Vec<_> = parts.iter().map(|part| self.drop_function(part)).collect();
        if glue.iter().any(Option::is_some) {
            arguments.extend(
                glue.into_iter()
                    .map(|part| part.unwrap_or_else(|| js.undefined())),
            );
        }
        js.call(
            self.runtime_member(namespace, OptionResultMethod::IntoIter.as_str()),
            arguments,
        )
    }
}

/// `ty` under any boxes, which hold an iterator as the iterator itself.
fn unboxed(mut ty: &Type) -> &Type {
    while let Type::Std(StdType::Box, held) = ty
        && let Some(inner) = held.first()
    {
        ty = inner;
    }
    ty
}

impl TsCodegen<'_, '_> {
    /// The iterator supertraits beside `Iterator` the trait `trait_id` of the crate's has,
    /// directly or through supertraits of the crate's, whose records an object's vtable holds.
    fn iterator_supertraits(
        &self,
        trait_id: TraitId,
        seen: &mut Vec<TraitId>,
    ) -> Vec<IteratorSupertrait> {
        let mut reached = Vec::new();
        if seen.contains(&trait_id) {
            return reached;
        }
        seen.push(trait_id);
        let Some(declaration) = self.index.user_trait(trait_id) else {
            return reached;
        };
        for supertrait in &declaration.supertraits {
            let found = if supertrait.trait_id == TraitId::Std(StdTrait::DoubleEndedIterator) {
                vec![IteratorSupertrait::DoubleEnded]
            } else if supertrait.trait_id == TraitId::Std(StdTrait::ExactSizeIterator) {
                vec![IteratorSupertrait::ExactSize]
            } else if let TraitId::User(_) = supertrait.trait_id {
                self.iterator_supertraits(supertrait.trait_id, seen)
            } else {
                Vec::new()
            };
            for each in found {
                if !reached.contains(&each) {
                    reached.push(each);
                }
            }
        }
        reached
    }
}

/// What the trait object `ty` yields, where it names what it yields.
fn iterated_item(ty: &Type) -> Option<&Type> {
    let Type::TraitObject(object) = ty.peel_references() else {
        return None;
    };
    object.iterator_item().or_else(|| {
        object
            .associated
            .iter()
            .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Item))
            .map(|(_, item)| item)
    })
}
