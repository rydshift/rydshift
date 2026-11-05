//! A function of the crate's taken as a value where a call of it is handed more than its
//! arguments: a closure that calls it. A generic function is called at the types the program
//! names it at, with the witnesses of its bounds, its const arguments, its layouts and the drops
//! of its type parameters, and a method of a trait on the witness of the impl its proof selects.

use rydshift_ir::call::{Call, MethodArguments, Proof, TraitId};
use rydshift_ir::generics::GenericParam;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::callables::{ErasedOf, erased, owning_params};
use super::type_params;
use crate::body::Lowering;
use crate::index::Owner;
use crate::items::inout::handed;
use crate::runtime::panics;
use crate::swift::{Expression as SwiftExpression, Statement};
use crate::types::{changed_in_place, substituted};

impl<'ir> Lowering<'ir, '_> {
    /// The generic function `symbol`, of a module or of a type's own impl, as a value at what
    /// `call` names it at.
    pub(crate) fn generic_function_value(
        &mut self,
        symbol: SymbolId,
        call: &'ir Call,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let context = self.module.context;
        let Some((owner, function)) = context.index.function(symbol) else {
            return self
                .module
                .unsupported(Some(span), "a function of another crate as a value");
        };
        let parent = match owner {
            Owner::Module => None,
            Owner::Inherent(implementation) => Some(&implementation.generics),
            Owner::TraitImpl(_) | Owner::Trait(_) => {
                return self
                    .module
                    .unsupported(Some(span), "a generic method of a trait as a value");
            }
        };
        // A type parameter taken as a function is handed as one, which only a call's argument is.
        let takes_closures = parent
            .is_some_and(|generics| !erased(generics, ErasedOf::Parent).is_empty())
            || !erased(&function.generics, ErasedOf::Function).is_empty();
        if takes_closures {
            return self.module.unsupported(
                Some(span),
                "a generic function that takes a closure as a value",
            );
        }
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
        if bounds().any(|bound| self.module.direct_protocol(bound.trait_id).is_some()) {
            return self.module.unsupported(
                Some(span),
                "a generic function bound by a protocol of Swift's as a value",
            );
        }
        // A function of a type's own impl is the type's at the types the program names it at.
        let callee = match owner {
            Owner::Inherent(implementation) if implementation.on_its_type() => {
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
        let mut taken = Vec::new();
        for declared in function.parameter_types() {
            let ty = substituted(&declared, &params, &call.type_arguments);
            // Generic code writes a `&mut` of an object of the runtime's through a `MutRef`.
            if let Type::Reference {
                mutable: true,
                pointee: generic,
            } = declared.as_ref()
                && let Type::Parameter(_) = generic.as_ref()
                && let Type::Reference { pointee, .. } = &ty
                && changed_in_place(pointee)
            {
                return self.module.unsupported(
                    Some(span),
                    "a generic function that takes a `&mut` of an object of the runtime's as a value",
                );
            }
            taken.push((self.fresh("argument"), self.ty(&ty, span)?));
        }
        let mut body = Vec::new();
        let mut values: Vec<SwiftExpression> = taken
            .iter()
            .enumerate()
            .map(|(position, (name, _))| {
                handed(function, position, SwiftExpression::Name(name.clone()))
            })
            .collect();
        values.extend(self.module.call_witnesses(bounds(), call, span)?);
        values.extend(self.const_arguments(&call.const_arguments, span, &mut body)?);
        values.extend(self.module.handed_layouts(
            call.layouts,
            &self.module.needed_layouts(symbol),
            span,
        )?);
        values.extend(self.module.drop_glue_arguments(
            params.iter(),
            bounds(),
            &owning_params(&function.generics),
            &call.type_arguments,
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
            values.push(self.caller_location(caller, span)?);
        }
        let output = substituted(&function.output, &params, &call.type_arguments);
        body.push(Statement::Return(Some(callee.call(values).tried())));
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(&output, span)?,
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
        method: SymbolId,
        proof: &Proof,
        own: &MethodArguments,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(declared) = self.module.context.index.trait_method(method) else {
            self.module.error(
                span,
                "rydshift: a method of a trait as a value without its declaration",
            );
            return None;
        };
        if declared.caller.handed() {
            return self.module.unsupported(
                Some(span),
                "a `#[track_caller]` method of a trait as a value",
            );
        }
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
        // A type parameter taken as a function is handed as one, which only a call's argument is,
        // and a constant only a function of a module or of a type's own impl is handed.
        let takes_closures = !erased(&declared.generics, ErasedOf::Function).is_empty();
        if takes_closures || !own.const_arguments.is_empty() {
            return self
                .module
                .unsupported(Some(span), "a generic method of a trait as a value");
        }
        let Type::Function { params, output, .. } = ty else {
            self.module.error(
                span,
                "rydshift: a method of a trait as a value of no function's type",
            );
            return None;
        };
        // Generic code writes a `&mut` of an object of the runtime's through a `MutRef`.
        for (declared, instantiated) in declared.params.iter().zip(params) {
            if let Type::Reference {
                mutable: true,
                pointee: generic,
            } = declared
                && let Type::Parameter(param) = generic.as_ref()
                && !param.is_self
                && let Type::Reference { pointee, .. } = instantiated
                && changed_in_place(pointee)
            {
                return self.module.unsupported(
                    Some(span),
                    "a generic function that takes a `&mut` of an object of the runtime's as a value",
                );
            }
        }
        let name = self.symbol_name(method, span)?;
        let member =
            SwiftExpression::TypeName(self.module.witness_type(proof, span)?).member(&name);
        let mut taken = Vec::new();
        for param in params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let mut arguments: Vec<SwiftExpression> = taken
            .iter()
            .enumerate()
            .map(|(position, (name, _))| {
                let value = SwiftExpression::Name(name.clone());
                if crate::items::inout::requirement_place(declared, position).is_some() {
                    SwiftExpression::InOut(Box::new(value.member("value")))
                } else {
                    value
                }
            })
            .collect();
        arguments.extend(self.module.proof_witnesses(
            declared.generics.bounds.iter(),
            &own.proofs,
            span,
        )?);
        arguments.extend(self.module.handed_layouts(
            own.layouts,
            &self.module.required_layouts(method),
            span,
        )?);
        // The trait's type arguments come first, then the method's own.
        let held = type_params(&trait_item.generics).count();
        arguments.extend(self.module.method_drop_glues(
            trait_item,
            &declared.generics,
            own.type_arguments.get(held..).unwrap_or_default(),
            span,
        )?);
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(output, span)?,
            body: vec![Statement::Return(Some(member.call(arguments).tried()))],
        })
    }
}
