//! A function of the crate's taken as a value where a call of it is handed more than its
//! arguments: a closure that calls it. A generic function is called at the types the program
//! names it at, with the witnesses of its bounds, its const arguments, its layouts and the drops
//! of its type parameters, and a method of a trait on the witness of the impl its proof selects.

use std::borrow::Cow;

use rydshift_ir::call::{Call, MethodArguments, Proof, ProofSource, TraitId};
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::item::{CallerKind, RequirementCaller};
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::callables::owning_params;
use super::handed::Callee;
use super::type_params;
use crate::body::Lowering;
use crate::body::addressed_references::signatures::Slot;
use crate::body::addressed_references::{fixed, unplaced_slice};
use crate::index::Owner;
use crate::items::inout::handed;
use crate::items::names::shim_name;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::substituted::substituted;

/// A method of a trait as a value, and where it reports a panic where it tracks its caller.
pub(crate) struct TraitFunctionValue<'ir> {
    pub method: SymbolId,
    pub proof: &'ir Proof,
    pub own: &'ir MethodArguments,
    pub caller: Option<CallerLocation>,
}

impl<'ir> Lowering<'ir, '_> {
    /// The generic function `symbol`, of a module or of a type's own impl, as a value of `ty` at
    /// what `call` names it at.
    pub(crate) fn generic_function_value(
        &mut self,
        symbol: SymbolId,
        call: &'ir Call,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let context = self.module.context;
        let Some((owner, function)) = context.index.function(symbol) else {
            self.module.error(
                span,
                "rydshift: a function value reached Swift lowering without its indexed definition",
            );
            return None;
        };
        let parent = match owner {
            Owner::Module => None,
            Owner::Inherent(implementation) => Some(&implementation.generics),
            Owner::TraitImpl(_) | Owner::Trait(_) => {
                self.module.error(
                    span,
                    "rydshift: a trait function value reached generic function lowering",
                );
                return None;
            }
        };
        let params: Vec<GenericParam> = parent
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&function.generics.params)
            .cloned()
            .collect();
        let bounds = || {
            parent
                .into_iter()
                .flat_map(|generics| &generics.bounds)
                .chain(&function.generics.bounds)
        };
        // A function of a type's own impl is the type's at the types the program names it at.
        let callee = match owner {
            Owner::Inherent(implementation)
                if implementation.on_its_type() || self.module.specializes(implementation) =>
            {
                let ty = substituted(&implementation.self_ty, &params, &call.type_arguments);
                let name = self.symbol_name(symbol, span)?;
                Some(SwiftExpression::TypeName(self.ty(&ty, span)?).member(&name))
            }
            Owner::Module | Owner::Inherent(_) | Owner::TraitImpl(_) | Owner::Trait(_) => context
                .index
                .path(context.krate, symbol)
                .as_deref()
                .and_then(SwiftExpression::qualified),
        };
        let Some(callee) = callee else {
            self.module
                .error(span, "rydshift: a function with no path to it");
            return None;
        };
        let Type::Function {
            params: instantiated,
            output,
            ..
        } = ty
        else {
            self.module.error(
                span,
                "rydshift: a generic function as a value of no function's type",
            );
            return None;
        };
        let mut taken = Vec::new();
        for param in instantiated {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let declared_params = function.parameter_types();
        let mut body = Vec::new();
        let mut values = Vec::new();
        for (position, ((name, _), (declared, instantiated))) in taken
            .iter()
            .zip(declared_params.iter().zip(instantiated))
            .enumerate()
        {
            let value = SwiftExpression::Name(name.clone());
            let passed = crate::items::inout::passed_place(self.module.context, function, position)
                .is_some();
            let mut value = handed(self.module.context, function, position, value);
            // The function keeps the place of what it is handed, or holds it as the value.
            let keeps = self
                .module
                .signature_ref(function, Slot::Parameter(position), declared);
            let held = self.module.held_reference(instantiated);
            if let Type::Reference {
                mutable: false,
                pointee,
            } = instantiated
            {
                let slice = matches!(**pointee, Type::Slice(_));
                if keeps && !held {
                    self.unplaced(pointee, span);
                    value = if slice {
                        unplaced_slice(value)
                    } else {
                        fixed(value)
                    };
                } else if held && !keeps {
                    value = value.member(if slice { "shared" } else { "value" });
                }
            }
            if !passed {
                self.lend_generic_place(&mut value, (instantiated, declared), span, &mut body)?;
            }
            values.push(value);
        }
        // A closure is handed as a call hands its argument of the same type.
        let signature = Callee {
            parent,
            own: &function.generics,
            params: function.parameter_types(),
            lending: &function.lending,
            output: &function.output,
            folds: None,
            proofs: &call.proofs,
            named_at: None,
            selected: None,
            self_ty: None,
            given: Some(output),
        };
        let argument_types: Vec<&Type> = instantiated.iter().collect();
        let handed = self.handed_callables(
            &mut values,
            &argument_types,
            &signature,
            &call.type_arguments,
            span,
            &mut body,
        )?;
        let owning: Vec<GenericParamId> = parent
            .into_iter()
            .chain(std::iter::once(&function.generics))
            .flat_map(owning_params)
            .collect();
        let instantiation = self
            .module
            .call_instantiation(function, parent, &call.type_arguments);
        values.extend(self.module.call_witnesses(
            bounds(),
            &owning,
            call,
            (&handed.programs, &instantiation),
            span,
        )?);
        values.extend(
            self.module
                .const_argument_values(&call.const_arguments, span)?,
        );
        values.extend(self.module.handed_layouts(
            call.layouts,
            &self.module.needed_layouts(symbol),
            span,
        )?);
        let mut owning: Vec<_> = parent.into_iter().flat_map(owning_params).collect();
        owning.extend(owning_params(&function.generics));
        values.extend(self.module.drop_glue_arguments(
            params.iter(),
            bounds(),
            &owning,
            &call.type_arguments,
            (bounds(), &call.proofs),
            span,
        )?);
        let projections: Vec<_> = parent
            .into_iter()
            .flat_map(|generics| &generics.projections)
            .chain(&function.generics.projections)
            .cloned()
            .collect();
        values.extend(self.module.projected_drop_glues(
            bounds(),
            &projections,
            &call.proofs,
            span,
        )?);
        if let Some(caller) = call.caller {
            if caller == CallerLocation::Handed {
                taken.push((
                    self.fresh("call_site"),
                    crate::runtime::Runtime::Location.ty(Vec::new()),
                ));
                taken.push((
                    self.caller.clone(),
                    crate::runtime::Runtime::Location.ty(Vec::new()),
                ));
                values.push(SwiftExpression::Name(self.caller.clone()));
            } else {
                values.push(self.caller_location(caller, span)?);
            }
        }
        let called = self.given_back(callee.call(values).tried(), handed.given, span, &mut body)?;
        let called = self.finish_passed(handed.deferred, called, output, span, &mut body)?;
        body.push(Statement::Return(Some(called)));
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(output, span)?,
            body,
        })
    }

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
        for (position, ((name, _), (declared_param, instantiated))) in taken
            .iter()
            .zip(declared.params.iter().zip(params))
            .enumerate()
        {
            let value = SwiftExpression::Name(name.clone());
            self.module
                .refuse_unkept(declared_param, instantiated, span);
            self.module.keep_required(declared_param, instantiated);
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
        let called = self.finish_passed(handed.deferred, called, output, span, &mut body)?;
        body.push(Statement::Return(Some(called)));
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(output, span)?,
            body,
        })
    }
}
