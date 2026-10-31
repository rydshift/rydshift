//! Calls of the crate's functions, of its impls' methods and of its traits' methods. A call
//! passes, after its arguments, the witness of each bound of the callee's own that its proofs
//! select, then its const arguments and the layouts its site hands on, then a function that
//! drops a value of each type parameter whose values the callee may drop; a method of a trait
//! impl is called on the impl's witness, which holds the impl's. An argument the callee takes as
//! the runtime's `Owning` is handed as one (`generics/handed.rs`).

use std::borrow::Cow;

use rydshift_ir::call::{Call, CallItem, MethodArguments, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::host::swift::conformance::BuilderTypes;
use rydshift_ir::item::{Code, Function};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::generics::callables::owning_params;
use crate::generics::handed::Callee;
use crate::generics::own_bound;
use crate::index::Owner;
use crate::items::method_name;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{changed_in_place, replaceable};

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
                let bounds = || {
                    parent
                        .into_iter()
                        .flat_map(|generics| &generics.bounds)
                        .chain(&function.generics.bounds)
                };
                let projections: Vec<_> = parent
                    .into_iter()
                    .flat_map(|generics| &generics.projections)
                    .chain(&function.generics.projections)
                    .cloned()
                    .collect();
                let mut drops = self.module.drop_functions(
                    params(),
                    bounds(),
                    &owning_params(&function.generics),
                    &call.type_arguments,
                    span,
                )?;
                drops.extend(self.module.projected_drop_functions(
                    bounds(),
                    &projections,
                    &call.proofs,
                    span,
                )?);
                drops
            }
            Owner::TraitImpl(_) | Owner::Trait(_) => {
                self.module.refuse_glue_but_owning(
                    params(),
                    &owning_params(&function.generics),
                    &call.type_arguments,
                    span,
                )?;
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
                    .filter(|bound| self.module.witnessed(bound))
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
                        .filter(|bound| self.module.witnessed(bound))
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
                    .filter(|bound| self.module.witnessed(bound))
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
        self.lent_objects(&mut values, arguments, function, span, out)?;
        let signature = Callee {
            parent,
            own: &function.generics,
            params: function.parameter_types(),
            output: &function.output,
        };
        self.handed_callables(
            &mut values,
            arguments,
            &signature,
            &call.type_arguments,
            span,
            out,
        )?;
        values.extend(witnesses);
        // A function of a module or of a type's own impl is handed its const arguments and the
        // layouts it needs; a member of a witness neither.
        match owner {
            Owner::Module | Owner::Inherent(_) => {
                values.extend(self.const_arguments(&call.const_arguments, span, out)?);
                values.extend(self.module.handed_layouts(
                    call.layouts,
                    &self.module.needed_layouts(symbol),
                    span,
                )?);
            }
            Owner::TraitImpl(_) | Owner::Trait(_) => {}
        }
        values.extend(drops);
        Some(callee.call(values).tried())
    }

    /// `values`, the arguments of a call of `function`, each a `MutRef` where the parameter is a
    /// `&mut` of a type parameter and the argument one of an object of the runtime's, which is the
    /// object: generic code writes through the reference, and the object takes what it writes in
    /// place, as an assignment through a `&mut` of it does.
    fn lent_objects(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        function: &'ir Function,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let Code::Body { params, .. } = &function.code else {
            return Some(());
        };
        for ((value, argument), param) in values.iter_mut().zip(arguments).zip(params) {
            let Type::Reference {
                mutable: true,
                pointee: generic,
            } = &param.ty
            else {
                continue;
            };
            let Type::Reference {
                mutable: true,
                pointee,
            } = &argument.ty
            else {
                continue;
            };
            if !matches!(**generic, Type::Parameter(_)) || !changed_in_place(pointee) {
                continue;
            }
            if !replaceable(pointee) {
                return self.module.unsupported(
                    Some(span),
                    "a `&mut` of this object of the runtime's handed to generic code",
                );
            }
            let object = if self.settled(value) {
                value.clone()
            } else {
                self.spill(value.clone(), out)
            };
            let ty = self.ty(pointee, span)?;
            let written = self.fresh("written");
            *value = Runtime::MutRef.value().call_with(vec![
                Argument {
                    label: Some("get".to_owned()),
                    value: SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: None,
                        output: ty.clone(),
                        body: vec![Statement::Return(Some(object.clone()))],
                    },
                },
                Argument {
                    label: Some("set".to_owned()),
                    value: SwiftExpression::Closure {
                        params: vec![(written.clone(), ty)],
                        throws: None,
                        output: SwiftType::unit(),
                        body: vec![Statement::Let {
                            name: "_".to_owned(),
                            ty: None,
                            value: Some(
                                object
                                    .member("replace")
                                    .call_labelled("with", SwiftExpression::Name(written)),
                            ),
                        }],
                    },
                },
            ]);
        }
        Some(())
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
        // A trait object's vtable is the closures the object holds.
        if matches!(proof.source, ProofSource::Vtable { .. }) {
            return self.object_call(method, proof, arguments, span, out);
        }
        let name = self.symbol_name(method, span)?;
        let witness = self.module.witness_type(proof, span)?;
        let mut values = self.operands(arguments.iter(), out)?;
        let parent = match &call.item {
            CallItem::TraitMethod {
                trait_id: TraitId::User(trait_symbol),
                ..
            } => self
                .module
                .context
                .index
                .trait_item(*trait_symbol)
                .map(|trait_item| &trait_item.generics),
            CallItem::TraitMethod {
                trait_id: TraitId::Std(_),
                ..
            }
            | CallItem::Function(_)
            | CallItem::Std(_)
            | CallItem::Host(_) => None,
        };
        let signature = Callee {
            parent,
            own: &declared.generics,
            params: declared.params.iter().map(Cow::Borrowed).collect(),
            output: &declared.output,
        };
        self.handed_callables(
            &mut values,
            arguments,
            &signature,
            &call.type_arguments,
            span,
            out,
        )?;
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

    /// The method `method` of a trait of the crate's as a value of `ty`: a closure that calls the
    /// member of the witness of the impl `proof` selects, which Swift isolates where it is written,
    /// as it does not a member of a witness whose conformance may be isolated. One with generics
    /// of its own would need its bounds' witnesses.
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
        let Type::Function { params, output, .. } = ty else {
            self.module.error(
                span,
                "rydshift: a method of a trait as a value of no function's type",
            );
            return None;
        };
        let name = self.symbol_name(method, span)?;
        let member =
            SwiftExpression::TypeName(self.module.witness_type(proof, span)?).member(&name);
        let mut taken = Vec::new();
        for param in params {
            taken.push((self.fresh("argument"), self.ty(param, span)?));
        }
        let arguments = taken
            .iter()
            .map(|(name, _)| SwiftExpression::Name(name.clone()))
            .collect();
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panic_type()),
            output: self.ty(output, span)?,
            body: vec![Statement::Return(Some(member.call(arguments).tried()))],
        })
    }

    /// The name the crate gives `symbol`.
    fn symbol_name(&self, symbol: SymbolId, span: SpanId) -> Option<String> {
        let name = self.module.symbol_name(symbol);
        if name.is_none() {
            self.module.error(
                span,
                "rydshift: a call of an item the symbol table does not name",
            );
        }
        name
    }
}
