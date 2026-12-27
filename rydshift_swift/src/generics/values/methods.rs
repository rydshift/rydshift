//! A method of a trait of the crate's taken as a value: a closure that calls it on the witness of the
//! impl its proof selects.

use std::borrow::Cow;

use rydshift_ir::call::{MethodArguments, Proof, ProofSource, TraitId};
use rydshift_ir::item::{CallerKind, RequirementCaller};
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::callables::owning_params;
use super::super::handed::Callee;
use super::super::type_params;
use crate::body::Lowering;
use crate::body::addressed_references::signatures::names_parameter;
use crate::items::names::shim_name;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement};

/// A method of a trait as a value, and where it reports a panic where it tracks its caller.
pub(crate) struct TraitFunctionValue<'ir> {
    pub method: SymbolId,
    pub proof: &'ir Proof,
    pub own: &'ir MethodArguments,
    pub caller: Option<CallerLocation>,
}

impl<'ir> Lowering<'ir, '_> {
    /// The method `method` of a trait of the crate's as a value of `ty`: a closure that calls the
    /// member of the witness of the impl `proof` selects, which Swift isolates where it is written,
    /// as it does not a member of a witness whose conformance may be isolated. One generic over
    /// types of its own is handed, after its arguments, the witnesses of its own bounds and the
    /// drops of its own type parameters at what `own` names them.
    pub(crate) fn trait_function_value(
        &mut self,
        value: TraitFunctionValue<'ir>,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let TraitFunctionValue {
            method,
            proof,
            own,
            caller,
        } = value;
        let Some(declared) = self.module.context.index.trait_method(method) else {
            self.module.error(
                span,
                "rydshift: a method of a trait as a value without its declaration",
            );
            return None;
        };
        let trait_item = match proof.trait_ref.trait_id {
            TraitId::User(symbol) => self.module.context.index.trait_item(symbol),
            TraitId::Std(_) => None,
        };
        let Some(trait_item) = trait_item else {
            self.module.error(
                span,
                "rydshift: a method of a trait as a value without its declaration",
            );
            return None;
        };
        let Type::Function { params, output, .. } = ty else {
            self.module.error(
                span,
                "rydshift: a method of a trait as a value of no function's type",
            );
            return None;
        };
        if let Some((trait_id, conformance)) = self.module.asked_of_content(proof, declared) {
            let mut taken = Vec::new();
            let mut values = Vec::new();
            for param in params {
                let name = self.fresh("argument");
                values.push((SwiftExpression::Name(name.clone()), param));
                taken.push((name, self.ty(param, span)?));
            }
            let mut body = Vec::new();
            let given = self.conformer_requirement(
                (trait_id, conformance),
                method,
                values,
                caller,
                span,
                &mut body,
            )?;
            body.push(Statement::Return(Some(given)));
            return Some(SwiftExpression::Closure {
                params: taken,
                throws: Some(panics()),
                output: self.ty(output, span)?,
                body,
            });
        }
        let name = self.symbol_name(method, span)?;
        let definition = match &proof.source {
            ProofSource::Local(implementation) => self
                .module
                .context
                .index
                .implementation(*implementation)
                .and_then(|implementation| {
                    implementation.functions.iter().find(|function| {
                        self.module
                            .symbol_name(function.symbol)
                            .is_some_and(|function_name| function_name == name)
                    })
                })
                .and_then(|function| match function.caller {
                    CallerKind::Tracked { definition } => Some(definition),
                    CallerKind::Own => None,
                }),
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => None,
        };
        let witness = SwiftExpression::TypeName(self.module.witness_type(proof, span)?);
        // A requirement that takes the caller's location is handed it where the impl is not
        // known; where nothing says where the value is called, the shim of a method only some
        // impl tracks hands each impl its own definition, as Rust's shim does.
        let unlocated = definition.is_none()
            && caller.is_none()
            && declared.caller == RequirementCaller::ImplTracked;
        let member = if unlocated {
            witness.member(&shim_name(&name))
        } else {
            witness.member(&name)
        };
        let mut taken = Vec::new();
        for param in params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let mut body = Vec::new();
        let mut arguments = Vec::new();
        let mut kept = Vec::new();
        for (position, ((name, _), (declared_param, instantiated))) in taken
            .iter()
            .zip(declared.params.iter().zip(params))
            .enumerate()
        {
            let value = SwiftExpression::Name(name.clone());
            self.module
                .refuse_unkept(declared_param, instantiated, span);
            self.module.keep_required(declared_param, instantiated);
            kept.push(names_parameter(declared_param) && self.module.held_reference(instantiated));
            let passed = crate::items::inout::requirement_place(declared, position).is_some();
            arguments.push(if passed {
                SwiftExpression::InOut(Box::new(value.member("value")))
            } else {
                let mut value = value;
                self.lend_generic_place(
                    &mut value,
                    (instantiated, declared_param),
                    span,
                    &mut body,
                )?;
                value
            });
        }
        // A closure is handed as a call hands its argument of the same type.
        let signature = Callee {
            parent: Some(&trait_item.generics),
            own: &declared.generics,
            params: declared.params.iter().map(Cow::Borrowed).collect(),
            lending: &declared.lending,
            output: &declared.output,
            folds: None,
            proofs: &own.proofs,
            named_at: None,
            selected: None,
            self_ty: None,
            given: Some(output),
        };
        let argument_types: Vec<&Type> = params.iter().collect();
        let handed = self.handed_callables(
            &mut arguments,
            &argument_types,
            &signature,
            &own.type_arguments,
            span,
            &mut body,
        )?;
        // What the impl or the method holds a `Cow` as, as a call of the method hands it one.
        let mut deferred = handed.deferred;
        self.plain_selves(
            &mut arguments,
            (Some(proof), &declared.params),
            (&argument_types, &kept),
            span,
        );
        self.witnessed_method_cows(
            &mut arguments,
            (&argument_types, &declared.params, &declared.generics),
            &own.proofs,
            span,
        );
        let declared_params: Vec<&Type> = declared.params.iter().collect();
        self.lent_within_cows(
            &mut arguments,
            (&argument_types, &declared_params, &own.proofs),
            span,
            (&mut body, &mut deferred),
        )?;
        arguments.extend(self.module.proof_witnesses(
            declared.generics.bounds.iter(),
            &owning_params(&declared.generics),
            &own.proofs,
            &handed.programs,
            span,
        )?);
        arguments.extend(self.module.handed_layouts(
            own.layouts,
            &self.module.required_layouts(method),
            span,
        )?);
        arguments.extend(
            self.module
                .const_argument_values(&own.const_arguments, span)?,
        );
        // The trait's type arguments come first, then the method's own.
        let held = type_params(&trait_item.generics).count();
        arguments.extend(self.module.method_drop_glues(
            trait_item,
            &declared.generics,
            own.type_arguments.get(held..).unwrap_or_default(),
            &own.proofs,
            span,
        )?);
        // A value whose type takes the locations a call hands is handed on the caller's, as a
        // function's is, where the library fixes the site it reports.
        let caller = match caller {
            Some(CallerLocation::Std(_)) if self.module.takes_locations(ty) => {
                Some(CallerLocation::Handed)
            }
            other => other,
        };
        // An impl that tracks its caller is handed where the value's use says it reports a
        // panic, and its definition, as Rust's shim reports it, where nothing says.
        if let Some(definition) = definition {
            arguments.push(match caller {
                Some(CallerLocation::Handed) => {
                    taken.push((
                        self.fresh("call_site"),
                        crate::runtime::Runtime::Location.ty(Vec::new()),
                    ));
                    taken.push((
                        self.caller.clone(),
                        crate::runtime::Runtime::Location.ty(Vec::new()),
                    ));
                    SwiftExpression::Name(self.caller.clone())
                }
                Some(caller) => self.caller_location(caller, span)?,
                None => self.panic_location(definition, span)?,
            });
        } else if matches!(
            declared.caller,
            RequirementCaller::Tracked | RequirementCaller::ImplTracked
        ) && !unlocated
        {
            arguments.push(match caller {
                Some(CallerLocation::Handed) => {
                    taken.push((
                        self.fresh("call_site"),
                        crate::runtime::Runtime::Location.ty(Vec::new()),
                    ));
                    taken.push((
                        self.caller.clone(),
                        crate::runtime::Runtime::Location.ty(Vec::new()),
                    ));
                    SwiftExpression::Name(self.caller.clone())
                }
                Some(caller) => self.caller_location(caller, span)?,
                None => {
                    self.module.error(
                        span,
                        "rydshift: a method every impl tracks, as a value without where it is called",
                    );
                    return None;
                }
            });
        }
        let called = self.given_back(
            member.call(arguments).tried(),
            handed.given,
            span,
            &mut body,
        )?;
        let proved = (&declared.output, &declared.generics, own.proofs.as_slice());
        let called = self.given_method_cow(called, proved, output, span)?;
        let called = self.finish_passed(deferred, called, output, span, &mut body)?;
        body.push(Statement::Return(Some(called)));
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(output, span)?,
            body,
        })
    }
}
