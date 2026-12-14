//! What a member of an impl's record of `Iterator` or `Hasher` takes of what steps or hashes into
//! a type which is the name of its own state, as an enum of no data is: such a value is lent as
//! its place, typed as the value (`lent` of the runtime).

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::call::TraitId;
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
    /// How the receiver `concrete` of a method of `trait_id`'s impl takes what it is lent: none
    /// where that is the object the impl keeps.
    pub(crate) fn lent_receiver(&self, trait_id: TraitId, concrete: &Type) -> Option<Lent> {
        let concrete = unpinned(concrete);
        let (how, value) = match concrete {
            Type::Reference { mutable, pointee } => (
                if *mutable { Lent::Place } else { Lent::Value },
                pointee.as_ref(),
            ),
            owned => (Lent::Value, owned),
        };
        (lends(trait_id)
            && !matches!(value, Type::Parameter(_) | Type::Projection { .. })
            && boxed_mutable_reference(value, self.index))
        .then_some(how)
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
        };
        self.js.call(self.runtime(read), [argument])
    }
}
