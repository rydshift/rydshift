//! What a member of an impl's record takes of generic code that steps or hashes into a type which
//! is the name of its own state, as an enum of no data is: generic code lends such a value as its
//! place, typed as the value (`lent` of the runtime).

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::Generics;
use rydshift_ir::item::{Trait, TraitMethod};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use super::either::unpinned;
use crate::TsCodegen;
use crate::runtime::RuntimeValue;
use crate::runtime::types::RuntimeType;
use crate::types::boxed::boxed_mutable_reference;

/// How an impl's function takes what generic code lends of a value.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Lent {
    /// By `&mut`, which is the value's place.
    Place,
    /// By value or by `&`, which is the value the place holds.
    Value,
    /// By `&mut` in an impl generic over the value, which holds it as generic code does: the
    /// object, or the place of the name of a state.
    Itself,
}

/// Whether the standard `trait_id` is one whose bound lends a value as itself.
fn lends(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(
            StdTrait::Iterator
                | StdTrait::DoubleEndedIterator
                | StdTrait::ExactSizeIterator
                | StdTrait::Hasher
        )
    )
}

impl<'a> TsCodegen<'_, 'a> {
    /// How the parameter at `index`, of the type `concrete` at the impl, takes what generic code
    /// lends of `trait_id`'s method: none where a lent value is the object the impl keeps.
    /// `declared` is the trait and its method, where it is the crate's.
    pub(crate) fn lent_parameter(
        &self,
        trait_id: TraitId,
        declared: Option<(&Trait, &TraitMethod)>,
        index: usize,
        concrete: &Type,
    ) -> Option<Lent> {
        let concrete = unpinned(concrete);
        let (how, value) = match concrete {
            Type::Reference { mutable, pointee } => (
                if *mutable { Lent::Place } else { Lent::Value },
                pointee.as_ref(),
            ),
            owned => (Lent::Value, owned),
        };
        if matches!(value, Type::Parameter(_) | Type::Projection { .. })
            || !boxed_mutable_reference(value, self.index)
        {
            return None;
        }
        let lent = match declared {
            None => index == 0 && lends(trait_id),
            Some((declaration, method)) => {
                let Type::Reference {
                    mutable: true,
                    pointee,
                } = unpinned(method.params.get(index)?)
                else {
                    return None;
                };
                self.lent_where(&[&declaration.generics, &method.generics], pointee)
            }
        };
        lent.then_some(how)
    }

    /// Whether a parameter of the type `concrete` of a function of an impl, generic by `generics`,
    /// is a `&mut` of what the impl itself lends as itself.
    pub(super) fn held_itself(&self, generics: &[&Generics], concrete: &Type) -> Option<Lent> {
        let Type::Reference {
            mutable: true,
            pointee,
        } = unpinned(concrete)
        else {
            return None;
        };
        self.lent_where(generics, pointee).then_some(Lent::Itself)
    }

    /// Whether `declared`, a parameter other than the receiver of a method generic by `generics`,
    /// is a `&mut` the method takes as what it lends.
    pub(crate) fn lends_itself(&self, generics: &[&Generics], declared: &Type) -> bool {
        matches!(
            declared,
            Type::Reference { mutable: true, pointee }
                if !matches!(pointee.as_ref(), Type::Parameter(parameter) if parameter.is_self)
                    && self.lent_where(generics, pointee)
        )
    }

    /// Whether code generic by `generics` lends a place of type `pointee` as what it holds.
    fn lent_where(&self, generics: &[&Generics], pointee: &Type) -> bool {
        let bounds = generics
            .iter()
            .flat_map(|generics| generics.bounds.iter().cloned())
            .collect();
        let outer = self.bounds.replace(bounds);
        let lent = self.lent_itself(pointee);
        self.bounds.replace(outer);
        lent
    }

    /// The type of the parameter that takes a value of the type `concrete` is or borrows, lent or
    /// not.
    pub(crate) fn lent_parameter_type(&self, concrete: &Type) -> TSType<'a> {
        let value = self.compile_type(match unpinned(concrete) {
            Type::Reference { pointee, .. } => pointee,
            owned => owned,
        });
        self.js.ty_union(vec![
            value.clone_in(self.js.allocator()),
            self.runtime_type_with_arguments(RuntimeType::Ref, vec![value]),
        ])
    }

    /// `argument`, handed a lent value, as the impl's function takes it.
    pub(crate) fn lent_argument(&self, how: Lent, argument: JsExpression<'a>) -> JsExpression<'a> {
        let read = match how {
            Lent::Place => RuntimeValue::AsRef,
            Lent::Value => RuntimeValue::Deref,
            Lent::Itself => RuntimeValue::Lent,
        };
        self.js.call(self.runtime(read), [argument])
    }
}
