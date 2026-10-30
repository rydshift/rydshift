//! Calls of the crate's functions, of its impls' methods and of its traits' methods. A call
//! passes, after its arguments, the witness of each bound of the callee's own that its proofs
//! select, then a function that drops a value of each type parameter whose values the callee may
//! drop; a method of a trait impl is called on the impl's witness, which holds the impl's.

use rydshift_ir::call::{Call, MethodArguments, Proof};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::host::swift::conformance::BuilderTypes;
use rydshift_ir::item::{Code, Function};
use rydshift_ir::symbol::{SpanId, SymbolId};

use crate::body::Lowering;
use crate::generics::own_bound;
use crate::index::Owner;
use crate::items::method_name;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// A call of the crate's function `symbol`.
    pub(crate) fn function_call(
        &mut self,
        symbol: SymbolId,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !call.const_arguments.is_empty() {
            return self
                .module
                .unsupported(Some(span), "a call of a function generic over constants");
        }
        let context = self.module.context;
        let Some((owner, function)) = context.index.function(symbol) else {
            self.module.error(
                span,
                "rydshift: a call of a function the crate does not have",
            );
            return None;
        };
        let name = self.symbol_name(symbol, span)?;
        let parent = match owner {
            Owner::Inherent(implementation) | Owner::TraitImpl(implementation) => {
                Some(&implementation.generics)
            }
            Owner::Trait(trait_item) => Some(&trait_item.generics),
            Owner::Module => None,
        };
        let params = || {
            parent
                .into_iter()
                .flat_map(|generics| &generics.params)
                .chain(&function.generics.params)
        };
        // A function of a module or of a type's own impl is handed a function that drops a value
        // of each type parameter whose values it may drop; a trait's method drops none.
        let drops = match owner {
            Owner::Module | Owner::Inherent(_) => {
                let bounds = parent
                    .into_iter()
                    .flat_map(|generics| &generics.bounds)
                    .chain(&function.generics.bounds);
                self.module
                    .drop_functions(params(), bounds, &call.type_arguments, span)?
            }
            Owner::TraitImpl(_) | Owner::Trait(_) => {
                self.module
                    .refuse_handed_glue(params(), &call.type_arguments, span)?;
                Vec::new()
            }
        };
        let (callee, witnesses) = match owner {
            Owner::Module | Owner::Inherent(_) => {
                let Some(callee) = context
                    .index
                    .path(context.krate, symbol)
                    .as_deref()
                    .and_then(SwiftExpression::qualified)
                else {
                    self.module
                        .error(span, "rydshift: a function with no path to it");
                    return None;
                };
                let parent = match owner {
                    Owner::Inherent(implementation) => implementation.generics.bounds.as_slice(),
                    Owner::Module | Owner::TraitImpl(_) | Owner::Trait(_) => &[],
                };
                let bounds = parent.iter().chain(&function.generics.bounds);
                (callee, self.module.call_witnesses(bounds, call, span)?)
            }
            Owner::TraitImpl(implementation) => {
                let Some(trait_ref) = &implementation.trait_ref else {
                    self.module
                        .error(span, "rydshift: a trait impl without its trait");
                    return None;
                };
                // The proofs of the impl's bounds select its witness; those of the method's own
                // are its witnesses, handed after its arguments.
                let parent = implementation
                    .generics
                    .bounds
                    .iter()
                    .filter(|bound| self.module.witnessed(bound.trait_id))
                    .count();
                let own = call.proofs.get(parent..).unwrap_or_default();
                let witness = self.module.impl_witness(
                    implementation,
                    &call.type_arguments,
                    &call.proofs,
                    span,
                )?;
                let member = method_name(&name, trait_ref.trait_id);
                (
                    SwiftExpression::TypeName(witness).member(&member),
                    self.module
                        .proof_witnesses(function.generics.bounds.iter(), own, span)?,
                )
            }
            Owner::Trait(trait_item) => {
                // The default method is called on the witness of the impl it is the default of,
                // which the proof of the trait's own bound selects.
                let position = own_bound(trait_item).map(|own| {
                    trait_item
                        .generics
                        .bounds
                        .iter()
                        .take(own)
                        .filter(|bound| self.module.witnessed(bound.trait_id))
                        .count()
                });
                let Some(proof) = position.and_then(|position| call.proofs.get(position)) else {
                    self.module.error(
                        span,
                        "rydshift: a call of a default method without the impl it is of",
                    );
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let parent = trait_item
                    .generics
                    .bounds
                    .iter()
                    .filter(|bound| self.module.witnessed(bound.trait_id))
                    .count();
                let own = call.proofs.get(parent..).unwrap_or_default();
                (
                    SwiftExpression::TypeName(witness).member(&name),
                    self.module
                        .proof_witnesses(function.generics.bounds.iter(), own, span)?,
                )
            }
        };
        let mut values = self.operands(arguments.iter(), out)?;
        let bounds: Vec<&TraitRef> = parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&function.generics.bounds)
            .collect();
        self.built_arguments(&mut values, arguments, function, &bounds, span, out)?;
        values.extend(witnesses);
        values.extend(drops);
        Some(callee.call(values).tried())
    }

    /// `values`, the arguments of a call of `function`, each made as a protocol's builder makes
    /// content where the parameter it is handed as is of a type parameter that protocol holds:
    /// Swift sees no tuple of views as a view, and its builder's tuple view is one. Every argument
    /// is held first, so each is evaluated in Rust's order.
    fn built_arguments(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        function: &'ir Function,
        bounds: &[&TraitRef],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let Code::Body { params, .. } = &function.code else {
            return Some(());
        };
        let builders: Vec<Option<&BuilderTypes>> = params
            .iter()
            .map(|param| self.module.builder_holding(bounds, &param.ty))
            .collect();
        if builders.iter().all(Option::is_none) {
            return Some(());
        }
        for value in values.iter_mut() {
            if !self.settled(value) {
                *value = self.spill(value.clone(), out);
            }
        }
        for ((value, argument), builder) in values.iter_mut().zip(arguments).zip(builders) {
            if let Some(builder) = builder {
                *value = self.built_value(value.clone(), &argument.ty, builder, span, out)?;
            }
        }
        Some(())
    }

    /// A call of the method `method` of a trait of the crate's, on the witness of the impl the
    /// call's proof selects.
    pub(crate) fn trait_method_call(
        &mut self,
        method: SymbolId,
        call: &'ir Call,
        arguments: &'ir [Expression],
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
        let name = self.symbol_name(method, span)?;
        let witness = self.module.witness_type(proof, span)?;
        let mut values = self.operands(arguments.iter(), out)?;
        values.extend(
            self.module
                .proof_witnesses(declared.generics.bounds.iter(), own, span)?,
        );
        Some(
            SwiftExpression::TypeName(witness)
                .member(&name)
                .call(values)
                .tried(),
        )
    }

    /// The method `method` of a trait of the crate's as a value: the member of the witness of the
    /// impl `proof` selects. One with generics of its own would need its bounds' witnesses.
    pub(crate) fn trait_function_value(
        &mut self,
        method: SymbolId,
        proof: &Proof,
        own: &MethodArguments,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(declared) = self.module.context.index.trait_method(method) else {
            self.module.error(
                span,
                "rydshift: a method of a trait as a value without its declaration",
            );
            return None;
        };
        let generic = declared
            .generics
            .params
            .iter()
            .any(|param| !param.id.is_self)
            || !declared.generics.bounds.is_empty()
            || !own.proofs.is_empty();
        if generic {
            return self
                .module
                .unsupported(Some(span), "a generic method of a trait as a value");
        }
        let name = self.symbol_name(method, span)?;
        Some(SwiftExpression::TypeName(self.module.witness_type(proof, span)?).member(&name))
    }

    /// The name the crate gives `symbol`.
    fn symbol_name(&self, symbol: SymbolId, span: SpanId) -> Option<String> {
        let name = self
            .module
            .context
            .krate
            .symbols
            .get(symbol)
            .map(|declared| declared.name.clone());
        if name.is_none() {
            self.module.error(
                span,
                "rydshift: a call of an item the symbol table does not name",
            );
        }
        name
    }
}
