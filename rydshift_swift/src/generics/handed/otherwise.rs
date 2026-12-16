//! Whether the callee holds a value of a type of its own otherwise than its caller holds the type
//! the call instantiates it at, which is what crosses the call.

use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{Captures, ObjectBinding, Type};

use super::super::callables::erased_by;
use super::super::crossed::adapters::stepped_range;
use super::super::crossed::{Held, Instantiation, owns_owning, tracks};
use super::super::type_params;
use super::owning_param;
use crate::SwiftCodegen;

impl SwiftCodegen<'_> {
    /// Whether the callee holds a value of `declared`, a type of its own, otherwise than its caller
    /// holds the type `instantiation` makes of it: a parameter it takes as a function the caller
    /// holds otherwise, or a closure that owns one where the caller's owns nothing.
    pub(in crate::generics) fn held_otherwise(
        &self,
        declared: &Type,
        instantiation: &Instantiation,
    ) -> bool {
        if let Some(value) = instantiation.declared_value(declared) {
            return self.held_otherwise(value, instantiation);
        }
        if let Some(stand_in) = instantiation.stand_in(declared) {
            return match &stand_in.held {
                Held::Iterator { .. } => true,
                Held::Impl { declared, within } => self.held_otherwise(declared, within),
            };
        }
        let otherwise = |part: &Type| self.held_otherwise(part, instantiation);
        let instantiated = |part: &Type| instantiation.instantiated(part);
        match declared {
            // A range of what the runtime steps, which the callee holds as its ends.
            Type::Std(StdType::Range | StdType::RangeInclusive | StdType::RangeFrom, _)
                if stepped_range(declared, instantiation).is_some() =>
            {
                true
            }
            // The callee takes it with the locations a call hands, as `Owning` where it may drop
            // it, and the caller holds it with them only where it tracks its caller.
            Type::Parameter(_) if instantiation.asserted_callable(declared).is_some() => true,
            // A function pointer is held beside its address, which the callee's function is not.
            Type::Parameter(param) => instantiation
                .erased
                .iter()
                .find(|erased| erased.param == *param)
                .is_some_and(|erased| {
                    self.calls_lent_place(erased, instantiation)
                        || matches!(
                            instantiated(declared),
                            Type::Function {
                                captures: Captures::Pointer,
                                ..
                            }
                        )
                        || !(instantiation.owning.contains(param)
                            == self.is_owning(&instantiated(declared))
                            && tracks(&instantiated(declared)))
                }),
            // A box of a function is its `Owning` on both sides, which crosses only where the
            // callee calls it with the locations a call hands and the caller's takes none, or where
            // it is a box of a value of the program's, which the callee holds as its function.
            Type::Std(StdType::Box, parts)
                if let Some(held) = parts.first()
                    && let Some(param) = owning_param(held, &instantiation.owning) =>
            {
                instantiation.program(param).is_some()
                    || !self.takes_locations(&instantiation.instantiated(held))
            }
            Type::Function {
                params,
                output,
                captures,
                cloning,
                ..
            } => {
                let changed = match captures {
                    Captures::Owned(held) => {
                        held.iter()
                            .any(|part| owns_owning(part, &instantiation.owning))
                            && !self.owning_closure(
                                &Captures::Owned(held.iter().map(instantiated).collect()),
                                *cloning,
                            )
                    }
                    Captures::None | Captures::Pointer | Captures::Unknown => false,
                };
                changed || params.iter().any(otherwise) || otherwise(output)
            }
            Type::Reference { pointee, .. } => {
                self.generic_place(declared, instantiation).is_some() || otherwise(pointee)
            }
            Type::RawPointer { pointee, .. } | Type::Slice(pointee) => otherwise(pointee),
            Type::Array { element, .. } => otherwise(element),
            // A parameter a struct's own declaration takes as a function it holds in that form on
            // both sides, as it was built.
            Type::Adt(symbol, parts, _) if let Some(adt) = self.context.index.adt(*symbol) => {
                let type_count = adt.type_argument_count();
                let held = type_params(&adt.generics)
                    .zip(parts.iter().take(type_count))
                    .filter(|(param, _)| !erased_by(param, adt.generics.bounds.iter()))
                    .map(|(_, part)| part);
                held.chain(parts.iter().skip(type_count)).any(otherwise)
            }
            Type::Tuple(parts) | Type::Adt(_, parts, _) => parts.iter().any(otherwise),
            // An iterator's class is generic at what it yields, a `&mut` of its type's argument
            // for one that lends.
            Type::Std(_, parts) => {
                parts.iter().any(otherwise)
                    || self
                        .iterator_class(declared)
                        .is_some_and(|class| class.parts.iter().any(otherwise))
            }
            // An object is written of its trait's arguments and the types it binds, as an
            // iterator's of what it yields.
            Type::TraitObject(object) => object
                .types()
                .chain(object.associated.iter().flat_map(ObjectBinding::types))
                .any(otherwise),
            // A value of an associated type generic over parameters of its own, which the callee
            // holds as `Any`, the caller holds as the type the impl gives where the call knows it.
            Type::Projection {
                trait_ref,
                associated,
            } => {
                let held = instantiated(declared);
                if self.erased_projection(trait_ref, associated).is_some() {
                    !self.holds_erased(&held)
                } else {
                    // What such a type's bound gives is known once it is a type of the caller's.
                    self.held_as_any(trait_ref, associated)
                        && !matches!(held, Type::Projection { .. })
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Host(_) => false,
        }
    }
}
