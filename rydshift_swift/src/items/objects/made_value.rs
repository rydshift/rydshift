//! The existential of a trait object of a trait of the crate's: its conformer, generic at the
//! witness of the impl the object is made by, over the value as that impl holds it.

use rydshift_ir::call::Proof;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use super::declaration::placed::PLACED;
use super::made::{Made, Pointer, unwritten};
use crate::body::Lowering;
use crate::generics::crossed::made::{HeldBy, ImplCrossing};
use crate::runtime::Runtime;
use crate::swift::{Cast, Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

impl Lowering<'_, '_> {
    /// The existential `object` of `symbol` made over `made`, whose conformer is generic over the
    /// impl witness `proof` selects.
    pub(super) fn object_value(
        &mut self,
        symbol: SymbolId,
        proof: &Proof,
        made_info: &Made<'_>,
        object: &TraitObject,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let made = made_info;
        // The impl's witness may reach what crossing the value to the impl registers, which is
        // registered after it is written.
        let deferred = self.module.deferring_crossings();
        let witness = self.module.witness_type(proof, span);
        let needed = self.module.deferred_crossings(deferred);
        let witness = witness?;
        let function = self.object_function_value(made, proof, &witness, span)?;
        // A box of a function is the function's `Owning`, which crosses as itself.
        let boxed_function = matches!(made.pointer, Pointer::Boxed)
            && self.module.callable_signature(made.concrete).is_some();
        let crossing = if boxed_function {
            None
        } else {
            self.module.impl_crossing(proof, object, span)?
        };
        // The value itself crosses only where the impl holds it otherwise.
        let value_crossing = crossing
            .as_ref()
            .filter(|crossing| crossing.value_crosses());
        let saved = self.module.recording_crossings();
        let held = self.held_by_impl(value_crossing, made, boxed_function, span, out);
        let recorded = self.module.recorded_crossings(saved);
        let (holder, value) = held?;
        self.module.proved_deferred(&needed, &recorded)?;
        let value = function.unwrap_or(value);
        let mut arguments = vec![witness];
        arguments.extend(self.implied_equalities(symbol, proof, object, span)?);
        let conformer = self
            .module
            .object_namespace_type(symbol, Some(span))?
            .member(holder, arguments);
        let mut arguments = vec![value, made.layout.rust(), made.glue.clone()];
        if self
            .module
            .object_holds_error(&self.module.object_shape_at(symbol, Some(span))?)
        {
            arguments.push(made.layout.identity());
        }
        arguments.extend(self.object_callables(symbol, made, object, span)?);
        let made = self.placed_object(
            SwiftExpression::TypeName(conformer).call(arguments),
            holder,
            made_info,
            object,
            span,
        );
        let Some(crossing) = crossing else {
            return Some(SwiftExpression::Cast {
                value: Box::new(made),
                ty: self.module.object_type_of(object, Some(span))?,
                cast: Cast::Up,
            });
        };
        // Made at the impl's types, the object crosses to the maker's.
        let made = SwiftExpression::Cast {
            value: Box::new(made),
            ty: self.impl_object_type(&crossing, span)?,
            cast: Cast::Up,
        };
        self.object_given_by_impl(made, &crossing, span, out)
    }

    /// What holds the value of `made` in the object, and the name of the conformer's holder of
    /// it: the impl of `value_crossing`, which holds the value otherwise, holds it crossed, a copy
    /// of what is lent and a view of the place of what is owned or lent mutably.
    fn held_by_impl(
        &mut self,
        value_crossing: Option<&ImplCrossing>,
        made: &Made<'_>,
        boxed_function: bool,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<(&'static str, SwiftExpression)> {
        Some(match (value_crossing, made.pointer) {
            // An impl that holds the value otherwise holds it crossed: a copy of what is lent, and
            // a view of the place of what is owned or lent mutably, which reaches the original.
            (Some(crossing), Pointer::Shared) => (
                "Lent",
                self.toward_impl(made.held.clone(), HeldBy::Copy, crossing, span, out)?,
            ),
            (Some(crossing), Pointer::Boxed) => (
                "Placed",
                self.toward_impl(made.held.clone(), HeldBy::Place, crossing, span, out)?,
            ),
            (Some(crossing), Pointer::Mutable) => {
                let place = if mutable_reference_is_object(made.concrete) {
                    unwritten(made.held.clone(), self.ty(made.concrete, span)?)
                } else {
                    made.held.clone()
                };
                (
                    "Placed",
                    self.toward_impl(place, HeldBy::Place, crossing, span, out)?,
                )
            }
            // A box of a function pointer holds its address beside the function.
            (None, Pointer::Boxed) if boxed_function && crate::types::is_pointer(made.concrete) => {
                (
                    "Boxed",
                    Runtime::Box
                        .value()
                        .call(vec![crate::runtime::owning::pointer_of_owning(&made.held)]),
                )
            }
            (None, Pointer::Boxed) if boxed_function => (
                "Boxed",
                Runtime::Box
                    .value()
                    .call(vec![made.held.clone().member("function")]),
            ),
            (None, Pointer::Boxed) => ("Boxed", made.held.clone()),
            (None, Pointer::Shared) => ("Lent", made.held.clone()),
            (None, Pointer::Mutable) if mutable_reference_is_object(made.concrete) => (
                "Placed",
                unwritten(made.held.clone(), self.ty(made.concrete, span)?),
            ),
            (None, Pointer::Mutable) => ("Placed", made.held.clone()),
        })
    }

    /// `conformer`, made by `holder` over `made`, at where the value lies: a box's value lies in
    /// the box, an object of the runtime's in itself, and another value where it was borrowed.
    fn placed_object(
        &self,
        conformer: SwiftExpression,
        holder: &str,
        made: &Made<'_>,
        object: &TraitObject,
        span: SpanId,
    ) -> SwiftExpression {
        let lying = match made.pointer {
            Pointer::Boxed => return conformer,
            Pointer::Shared | Pointer::Mutable if mutable_reference_is_object(made.concrete) => {
                Some(Runtime::PlaceAddress.value().call(vec![made.held.clone()]))
            }
            Pointer::Shared | Pointer::Mutable => made.address.clone(),
        };
        match lying {
            Some(lying) if holder != "Boxed" => conformer.member(PLACED).call_labelled("at", lying),
            Some(_) => conformer,
            None => {
                self.unplaced(&Type::TraitObject(Box::new(object.clone())), span);
                conformer
            }
        }
    }
}
