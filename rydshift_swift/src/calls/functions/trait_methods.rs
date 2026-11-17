//! A call of a method of a trait of the crate's, on the witness of the impl its proof selects.

use std::borrow::Cow;

use rydshift_ir::call::{Call, CallItem, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::generics::callables::owning_params;
use crate::generics::handed::Callee;
use crate::generics::type_params;
use crate::items::objects::calls::ObjectCallSite;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::mutable_reference_is_object;

impl<'ir> Lowering<'ir, '_> {
    /// A call of the method `method` of a trait of the crate's, on the witness of the impl the
    /// call's proof selects.
    pub(crate) fn trait_method_call(
        &mut self,
        method: SymbolId,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // The proof of the trait selects the witness; those of the method's own bounds are its
        // witnesses, handed after its arguments.
        let (Some((proof, own)), Some(declared)) = (
            call.proofs.split_first(),
            self.module.context.index.trait_method(method),
        ) else {
            self.module.error(
                span,
                "rydshift: a call of a method of a trait without its impl or its declaration",
            );
            return None;
        };
        // A trait object's vtable is the closures the object holds.
        if matches!(proof.source, ProofSource::Vtable { .. }) {
            let site = ObjectCallSite {
                caller: call.caller,
                arguments,
                output,
                span,
            };
            return self.object_call(method, proof, site, out);
        }
        let name = self.symbol_name(method, span)?;
        let witness = self.module.witness_type(proof, span)?;
        let places: Vec<Option<&Type>> = (0..arguments.len())
            .map(|position| crate::items::inout::requirement_place(declared, position))
            .collect();
        let passed: Vec<bool> = places.iter().map(Option::is_some).collect();
        let generic_slices: Vec<bool> = places
            .iter()
            .map(|place| {
                place.is_some_and(|ty| matches!(ty, Type::Parameter(_) | Type::Projection { .. }))
            })
            .collect();
        let mut passed_arguments =
            self.passed_arguments(&passed, &generic_slices, arguments, span, out)?;
        let values = &mut passed_arguments.values;
        for (position, ((value, argument), param)) in values
            .iter_mut()
            .zip(arguments)
            .zip(&declared.params)
            .enumerate()
        {
            if passed.get(position) == Some(&true) {
                continue;
            }
            let (
                Type::Reference {
                    mutable: true,
                    pointee: declared_pointee,
                },
                Type::Reference {
                    mutable: true,
                    pointee: argument_pointee,
                },
            ) = (param, &argument.ty)
            else {
                continue;
            };
            if !matches!(
                &**declared_pointee,
                Type::Parameter(_) | Type::Projection { .. }
            ) {
                continue;
            }
            // A mutable slice is lent to generic code as the place of its elements.
            if matches!(&**argument_pointee, Type::Slice(_)) {
                *value = value.clone().member("genericPlace");
                continue;
            }
            if !mutable_reference_is_object(argument_pointee) {
                continue;
            }
            let object = if self.settled(value) {
                value.clone()
            } else {
                self.spill(value.clone(), out)
            };
            *value = self.lent_object_reference(object, argument_pointee, span)?;
        }
        let trait_item = match &call.item {
            CallItem::TraitMethod {
                trait_id: TraitId::User(trait_symbol),
                ..
            } => self.module.context.index.trait_item(*trait_symbol),
            CallItem::TraitMethod {
                trait_id: TraitId::Std(_),
                ..
            }
            | CallItem::Function(_)
            | CallItem::Std(_)
            | CallItem::Host(_) => None,
        };
        let parent = trait_item.map(|trait_item| &trait_item.generics);
        let signature = Callee {
            parent,
            own: &declared.generics,
            params: declared.params.iter().map(Cow::Borrowed).collect(),
            output: &declared.output,
            folds: None,
        };
        let argument_types: Vec<&Type> = arguments.iter().map(|argument| &argument.ty).collect();
        let handed = self.handed_callables(
            values,
            &argument_types,
            &signature,
            &call.type_arguments,
            span,
            out,
        )?;
        passed_arguments.deferred.extend(handed.deferred);
        let given = handed.given;
        values.extend(self.module.proof_witnesses(
            declared.generics.bounds.iter(),
            &owning_params(&declared.generics),
            own,
            span,
        )?);
        // What the method's own type parameters build that the impl meeting it sorts by, then
        // the values of its own const parameters.
        values.extend(self.module.handed_layouts(
            call.layouts,
            &self.module.required_layouts(method),
            span,
        )?);
        values.extend(
            self.module
                .const_argument_values(&call.const_arguments, span)?,
        );
        // The trait's type arguments come first, then the method's own, whose drops it is handed.
        if let Some(trait_item) = trait_item {
            let held = type_params(&trait_item.generics).count();
            values.extend(self.module.method_drop_glues(
                trait_item,
                &declared.generics,
                call.type_arguments.get(held..).unwrap_or_default(),
                span,
            )?);
        }
        if let Some(caller) = call.caller {
            values.push(self.caller_location(caller, span)?);
        }
        let called = SwiftExpression::TypeName(witness)
            .member(&name)
            .call(std::mem::take(values))
            .tried();
        let called = self.given_back(called, given, span, out)?;
        let projected_slice = matches!(
            (&declared.output, output),
            (
                Type::Reference {
                    mutable: true,
                    pointee: declared,
                },
                Type::Reference {
                    mutable: true,
                    pointee: returned,
                },
            ) if matches!(declared.as_ref(), Type::Projection { .. })
                && matches!(returned.as_ref(), Type::Slice(_))
        );
        let called = if projected_slice {
            Runtime::MutSlice.value().call_labelled("slice", called)
        } else {
            called
        };
        self.finish_passed(passed_arguments.deferred, called, output, span, out)
    }
}
