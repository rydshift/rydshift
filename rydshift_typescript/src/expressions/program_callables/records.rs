//! The record of another trait of a value of the program's that generic code takes as a
//! function: generic code holds the function made of the value, so each member reads the value
//! that function holds, and a member that makes a value of the type gives back the function made
//! of it.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericParamId, GenericParamKind};
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::super::TsCodegen;
use super::super::super::names::value_case;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::ClosureMethod;
use super::super::super::runtime::trait_records::TraitMethod;
use super::shapes::{HeldShape, RecordShapes};

/// Whether `trait_id` is one of the function traits, which the function itself is called by.
fn function_trait(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
    )
}

impl<'a> TsCodegen<'_, 'a> {
    /// `record`, of `proof`, as generic code `call` hands a value of the program's as a function
    /// is handed it: one that reads the value, where `proof` is of another trait of that type.
    pub(crate) fn held_callable_record(
        &self,
        record: JsExpression<'a>,
        proof: &Proof,
        call: &Call,
        span: SpanId,
    ) -> JsExpression<'a> {
        let held = proof.trait_ref.self_ty.peel_references();
        // An `AssertUnwindSafe` of a callable is made a function by the standard library's impl.
        let unwind_safe = matches!(held, Type::Std(StdType::AssertUnwindSafe, _));
        let converted = !function_trait(proof.trait_ref.trait_id)
            && (unwind_safe || matches!(held, Type::Adt(..)))
            && call.callable_proofs().any(|other| {
                function_trait(other.trait_ref.trait_id)
                    && (unwind_safe || matches!(other.source, ProofSource::Local(_)))
                    && other.trait_ref.self_ty.peel_references() == held
            });
        if !converted {
            return record;
        }
        let js = &self.js;
        let remake = self.callable_remake(held, call, span);
        let mut shapes = self.user_trait_shapes(proof, held);
        shapes.given.extend(self.held_shapes(proof, held));
        if let Some((item, double_ended)) = self.iterator_item_shape(proof, held) {
            let iterator = RecordShapes::iterator(&item, double_ended);
            shapes.given.extend(iterator.given);
            shapes.called.extend(iterator.called);
        }
        shapes.lent.extend(self.gathered_shapes(proof, held));
        let [given, lent, called] = shapes.expressions(js);
        // The record reads what the function holds, so it is the function's record, which its
        // type as the value's does not say.
        JsExpression::new_ts_as_expression(
            SPAN,
            js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::HeldRecord.as_str()),
                [record, remake, given, lent, called],
            ),
            js.ty_never(),
            js,
        )
    }

    /// Each member of the record `proof` proves for `held`, a type of the program's, that gives
    /// values of it, with where in what it gives they are.
    fn held_shapes(&self, proof: &Proof, held: &Type) -> Vec<(String, HeldShape)> {
        let mut shapes: Vec<(String, HeldShape)> = self
            .remaking_members(proof, held)
            .into_iter()
            .map(|member| (member, HeldShape::Held))
            .collect();
        // A conversion that may fail gives the value in its `Ok`.
        let fallible = match proof.trait_ref.trait_id {
            TraitId::Std(StdTrait::TryFrom) => Some(TraitMethod::TryFrom),
            TraitId::Std(StdTrait::FromStr) => Some(TraitMethod::FromStr),
            TraitId::Std(_) | TraitId::User(_) => None,
        };
        shapes.extend(fallible.map(|method| {
            (
                method.as_str().to_owned(),
                HeldShape::Result(Some(Box::new(HeldShape::Held)), None),
            )
        }));
        shapes.extend(self.std_trait_shapes(proof, held));
        shapes
    }

    /// Each member of the record of the standard library's trait `proof` proves that gives what
    /// its trait names, where that holds values of `held`: an operator's output, an owned form,
    /// and what a conversion converts into.
    fn std_trait_shapes(&self, proof: &Proof, held: &Type) -> Vec<(String, HeldShape)> {
        let is_held = |ty: &Type| ty == held;
        let associated = |associated| self.impl_associated_reached(proof, associated);
        let shape = |ty: Option<&Type>| ty.and_then(|ty| HeldShape::of(ty, &is_held));
        let named =
            |method: &str, shape: Option<HeldShape>| shape.map(|shape| (method.to_owned(), shape));
        let TraitId::Std(standard) = proof.trait_ref.trait_id else {
            return Vec::new();
        };
        let output = || shape(associated(StdAssociatedType::Output));
        if let StdTrait::Binary(op) = standard {
            return TraitMethod::of_binary(op)
                .and_then(|method| named(method.as_str(), output()))
                .into_iter()
                .collect();
        }
        if let StdTrait::Unary(op) = standard {
            return named(TraitMethod::of_unary(op).as_str(), output())
                .into_iter()
                .collect();
        }
        // An owned form gives what the impl's `Owned` holds of the value's type; the standard
        // library's impl for every `Clone` type owns the type itself.
        if standard == StdTrait::ToOwned {
            let owned = associated(StdAssociatedType::Owned)
                .or_else(|| matches!(proof.source, ProofSource::Standard).then_some(held));
            return named(TraitMethod::ToOwned.as_str(), shape(owned))
                .into_iter()
                .collect();
        }
        if standard == StdTrait::Into {
            return named(
                TraitMethod::Into.as_str(),
                shape(proof.trait_ref.types().next()),
            )
            .into_iter()
            .collect();
        }
        if standard == StdTrait::TryInto {
            let target = shape(proof.trait_ref.types().next()).map(Box::new);
            let error = shape(associated(StdAssociatedType::Error)).map(Box::new);
            let converted =
                (target.is_some() || error.is_some()).then_some(HeldShape::Result(target, error));
            return named(TraitMethod::TryInto.as_str(), converted)
                .into_iter()
                .collect();
        }
        Vec::new()
    }

    /// Where the values of `held` are in each item of the iterator `proof` proves, or of the
    /// iterator of what makes one, whose record it holds, and whether it is double-ended.
    fn iterator_item_shape(&self, proof: &Proof, held: &Type) -> Option<(HeldShape, bool)> {
        let TraitId::Std(standard) = proof.trait_ref.trait_id else {
            return None;
        };
        let iterates = matches!(
            standard,
            StdTrait::Iterator
                | StdTrait::IntoIterator
                | StdTrait::ExactSizeIterator
                | StdTrait::DoubleEndedIterator
        );
        if !iterates {
            return None;
        }
        let item = self.impl_associated_reached(proof, StdAssociatedType::Item)?;
        let shape = HeldShape::of(item, &|ty: &Type| ty == held)?;
        Some((shape, standard == StdTrait::DoubleEndedIterator))
    }

    /// The member of the record of a trait that gathers values of what its argument names, where
    /// that holds values of `held`, with the iterable it is handed at its position: `Sum`,
    /// `Product` and `FromIterator` take it first, `Extend` after the value it extends.
    fn gathered_shapes(&self, proof: &Proof, held: &Type) -> Vec<(String, Vec<Option<HeldShape>>)> {
        let TraitId::Std(standard) = proof.trait_ref.trait_id else {
            return Vec::new();
        };
        let (method, position) = if standard == StdTrait::Sum {
            (TraitMethod::Sum, 0)
        } else if standard == StdTrait::Product {
            (TraitMethod::Product, 0)
        } else if standard == StdTrait::FromIterator {
            (TraitMethod::FromIter, 0)
        } else if standard == StdTrait::Extend {
            (TraitMethod::Extend, 1)
        } else {
            return Vec::new();
        };
        // `Sum` and `Product` default their argument to `Self`.
        let item = proof.trait_ref.types().next().unwrap_or(held);
        let Some(shape) = HeldShape::of(item, &|ty: &Type| ty == held) else {
            return Vec::new();
        };
        let mut params: Vec<Option<HeldShape>> = (0..position).map(|_| None).collect();
        params.push(Some(HeldShape::Items(Box::new(shape))));
        vec![(method.as_str().to_owned(), params)]
    }

    /// The type the impl `proof` selects, or the impl of a supertrait it reaches, gives its
    /// associated type `associated`.
    fn impl_associated_reached(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
    ) -> Option<&Type> {
        let own = if let ProofSource::Local(symbol) = proof.source {
            self.index
                .implementation_of(symbol)
                .and_then(|implementation| {
                    implementation
                        .associated_types
                        .iter()
                        .find(|value| value.id == AssociatedTypeId::Std(associated))
                        .map(|value| &value.ty)
                })
        } else {
            None
        };
        own.or_else(|| {
            proof
                .supertraits
                .iter()
                .find_map(|reached| self.impl_associated_reached(reached, associated))
        })
    }

    /// Each method of the trait of the crate's `proof` proves that gives values of `held`, as its
    /// `Self`, a parameter the bound hands it or an associated type the impl gives it, with where
    /// in what it gives they are, and each lent what holds them, with where at each parameter.
    fn user_trait_shapes(&self, proof: &Proof, held: &Type) -> RecordShapes {
        let Some(trait_item) = self.index.user_trait(proof.trait_ref.trait_id) else {
            return RecordShapes::default();
        };
        let handed: Vec<(&GenericParamId, &Type)> = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
            .map(|param| &param.id)
            .zip(proof.trait_ref.types())
            .collect();
        let given = |associated: &AssociatedTypeId| {
            let ProofSource::Local(symbol) = proof.source else {
                return false;
            };
            self.index
                .implementation_of(symbol)
                .is_some_and(|implementation| {
                    implementation
                        .associated_types
                        .iter()
                        .any(|value| value.id == *associated && value.ty == *held)
                })
        };
        let is_held = |ty: &Type| {
            if let Type::Parameter(parameter) = ty {
                return parameter.is_self
                    || handed
                        .iter()
                        .any(|(param, argument)| *param == parameter && *argument == held);
            }
            if let Type::Projection {
                trait_ref,
                associated,
            } = ty
            {
                return matches!(&trait_ref.self_ty, Type::Parameter(parameter) if parameter.is_self)
                    && given(associated);
            }
            ty == held
        };
        let mut shapes = RecordShapes::default();
        for method in &trait_item.methods {
            let Some(symbol) = self.krate.symbols.get(method.symbol) else {
                continue;
            };
            let name = value_case(&symbol.name);
            if let Some(shape) = HeldShape::of(&method.output, &is_held) {
                shapes.given.push((name.clone(), shape));
            }
            // A `&mut` of what holds the value's type inside another is written back; one of the
            // value itself is the place the function holds.
            let params: Vec<Option<HeldShape>> = method
                .params
                .iter()
                .map(|param| {
                    let Type::Reference {
                        mutable: true,
                        pointee,
                    } = param
                    else {
                        return None;
                    };
                    if is_held(pointee) {
                        return None;
                    }
                    HeldShape::of(pointee, &is_held)
                })
                .collect();
            if params.iter().any(Option::is_some) {
                shapes.lent.push((name, params));
            }
        }
        shapes
    }

    /// The members of the record `proof` proves for `held`, a type of the program's, that make a
    /// value of it: a clone, a default, a conversion into it, a sum or a product of it, and an
    /// operator whose impl gives it as its output.
    fn remaking_members(&self, proof: &Proof, held: &Type) -> Vec<String> {
        let trait_id = proof.trait_ref.trait_id;
        let gives_held = || self.impl_gives(proof, StdAssociatedType::Output, held);
        let lends_held = proof.trait_ref.types().next() == Some(held);
        let made =
            match trait_id {
                TraitId::Std(StdTrait::Clone) => Some(TraitMethod::Clone),
                TraitId::Std(StdTrait::Default) => Some(TraitMethod::Default),
                TraitId::Std(StdTrait::From) => Some(TraitMethod::From),
                TraitId::Std(StdTrait::FromIterator) => Some(TraitMethod::FromIter),
                TraitId::Std(StdTrait::Sum) => Some(TraitMethod::Sum),
                TraitId::Std(StdTrait::Product) => Some(TraitMethod::Product),
                // A view, a borrow or an index that lends a value of its own type lends the
                // function made of it.
                TraitId::Std(StdTrait::View(ViewTrait::AsRef)) if lends_held => {
                    Some(TraitMethod::AsRef)
                }
                TraitId::Std(StdTrait::View(ViewTrait::AsMut)) if lends_held => {
                    Some(TraitMethod::AsMut)
                }
                TraitId::Std(StdTrait::View(ViewTrait::Borrow)) if lends_held => {
                    Some(TraitMethod::Borrow)
                }
                TraitId::Std(StdTrait::View(ViewTrait::BorrowMut)) if lends_held => {
                    Some(TraitMethod::BorrowMut)
                }
                TraitId::Std(StdTrait::Index) if gives_held() => Some(TraitMethod::Index),
                TraitId::Std(StdTrait::Deref)
                    if self.impl_gives(proof, StdAssociatedType::Target, held) =>
                {
                    Some(TraitMethod::Deref)
                }
                TraitId::Std(StdTrait::DerefMut)
                    if proof.supertraits.iter().any(|reached| {
                        self.impl_gives(reached, StdAssociatedType::Target, held)
                    }) =>
                {
                    Some(TraitMethod::DerefMut)
                }
                TraitId::Std(StdTrait::IndexMut)
                    if proof.supertraits.iter().any(|indexed| {
                        self.impl_gives(indexed, StdAssociatedType::Output, held)
                    }) =>
                {
                    Some(TraitMethod::IndexMut)
                }
                TraitId::Std(_) => None,
                TraitId::User(_) => None,
            };
        made.map(|method| method.as_str().to_owned())
            .into_iter()
            .collect()
    }

    /// Whether the impl `proof` selects gives its associated type `associated` as `held`.
    fn impl_gives(&self, proof: &Proof, associated: StdAssociatedType, held: &Type) -> bool {
        let ProofSource::Local(symbol) = proof.source else {
            return false;
        };
        self.index
            .implementation_of(symbol)
            .is_some_and(|implementation| {
                implementation
                    .associated_types
                    .iter()
                    .any(|value| value.id == AssociatedTypeId::Std(associated) && value.ty == *held)
            })
    }
}
