//! A function of the crate's taken as a value where a call of it is handed more than its
//! arguments: a closure that calls it. A generic function is called at the types the program
//! names it at, with the witnesses of its bounds, its const arguments, its layouts and the drops
//! of its type parameters. A method of a trait is `values/methods.rs`.

pub(crate) mod methods;

use rydshift_ir::call::Call;
use rydshift_ir::generics::{GenericParam, GenericParamId};
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::callables::owning_params;
use super::handed::Callee;
use crate::body::Lowering;
use crate::body::addressed_references::signatures::Slot;
use crate::body::addressed_references::{fixed, unplaced_slice};
use crate::index::Owner;
use crate::items::inout::handed;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::substituted::substituted;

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
        let mut deferred = handed.deferred;
        let types = (argument_types.as_slice(), (function, parent, call));
        self.witnessed_values(&mut values, types, span, (&mut body, &mut deferred))?;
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
        self.module
            .hold_alike(function.passed_references(parent, &call.type_arguments));
        let called = self.given_kept_cow(called, function, output, span)?;
        let proved = (&function.output, call.proofs.as_slice());
        let called = self.given_witnessed_cow(called, proved, output, span)?;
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
