//! Calls of the crate's functions, of its impls' methods and of its traits' methods. A call
//! passes, after its arguments, the witness of each bound of the callee's own that its proofs
//! select, then its const arguments and the layouts its site hands on, then a function that
//! drops a value of each type parameter whose values the callee may drop; a method of a trait
//! impl is called on the impl's witness, which holds the impl's. An argument the callee takes as
//! the runtime's `Owning` is handed as one (`generics/handed.rs`).

use std::borrow::Cow;

use rydshift_ir::call::{Call, CallItem, ConstArgument, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::Function;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::generics::callables::owning_params;
use crate::generics::handed::Callee;
use crate::generics::{own_bound, type_params};
use crate::index::Owner;
use crate::items::inout::member_place;
use crate::items::names::method_name;
use crate::items::objects::calls::ObjectCallSite;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::substituted;
use crate::witnesses::Instantiated;

impl<'ir> Lowering<'ir, '_> {
    /// A call of the crate's function `symbol`.
    pub(crate) fn function_call(
        &mut self,
        symbol: SymbolId,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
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
        // of each type parameter whose values it may drop; a method of an impl's witness drops one
        // of the impl's by the glue the witness is handed, and a trait's method drops none of its
        // own.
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
                let mut drops = self.module.drop_glue_arguments(
                    params(),
                    bounds(),
                    &owning_params(&function.generics),
                    &call.type_arguments,
                    span,
                )?;
                drops.extend(self.module.projected_drop_glues(
                    bounds(),
                    &projections,
                    &call.proofs,
                    span,
                )?);
                drops
            }
            // A method of a trait of the crate's is handed the drops its requirement takes, of
            // its own type parameters; one of a trait of the standard library's none, but drops
            // the iterator or the iterable it takes through that one's witness.
            Owner::TraitImpl(implementation) => {
                let held = type_params(&implementation.generics).count();
                let own = call.type_arguments.get(held..).unwrap_or_default();
                match self.module.declared_method(implementation, function) {
                    Some((trait_item, method)) => {
                        self.module
                            .method_drop_glues(trait_item, &method.generics, own, span)?
                    }
                    None => {
                        let mut dropping_themselves = owning_params(&function.generics);
                        dropping_themselves.extend(
                            SwiftCodegen::iterated_glues(implementation, function)
                                .into_iter()
                                .map(|(param, _)| param),
                        );
                        self.module.refuse_glue_but_owning(
                            function.generics.params.iter(),
                            &dropping_themselves,
                            own,
                            span,
                        )?;
                        Vec::new()
                    }
                }
            }
            // A default drops none of its trait's type parameters but `Self`, which its witness
            // drops, and is handed the drops of its own as its requirement is.
            Owner::Trait(trait_item) => {
                let held = type_params(&trait_item.generics).count();
                self.module.refuse_glue_but_owning(
                    trait_item
                        .generics
                        .params
                        .iter()
                        .filter(|param| !param.id.is_self),
                    &[],
                    call.type_arguments.get(..held).unwrap_or_default(),
                    span,
                )?;
                self.module.method_drop_glues(
                    trait_item,
                    &function.generics,
                    call.type_arguments.get(held..).unwrap_or_default(),
                    span,
                )?
            }
        };
        let (callee, witnesses) = match owner {
            Owner::Module | Owner::Inherent(_) => {
                let qualified = context
                    .index
                    .path(context.krate, symbol)
                    .as_deref()
                    .and_then(SwiftExpression::qualified);
                // A function of an impl of a type at some of its arguments, or of one that takes a
                // parameter as a function type, is the type's at the call's.
                let callee = match owner {
                    Owner::Inherent(implementation)
                        if self.module.named_at_arguments(implementation) =>
                    {
                        let ty = substituted(
                            &implementation.self_ty,
                            &implementation.generics.params,
                            &call.type_arguments,
                        );
                        Some(SwiftExpression::TypeName(self.ty(&ty, span)?).member(&name))
                    }
                    Owner::Module | Owner::Inherent(_) | Owner::TraitImpl(_) | Owner::Trait(_) => {
                        qualified
                    }
                };
                let Some(callee) = callee else {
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
                let layouts = self.module.called_witness_layouts(
                    implementation.symbol,
                    symbol,
                    call.layouts,
                    span,
                )?;
                let instantiated = Instantiated {
                    types: &call.type_arguments,
                    proofs: &call.proofs,
                    consts: &call.const_arguments,
                    self_type: None,
                };
                let witness =
                    self.module
                        .laid_witness(implementation, instantiated, layouts, span)?;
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
        // Each place the function takes `inout` is handed as the place.
        let passed: Vec<bool> = (0..arguments.len())
            .map(|position| member_place(self.module.context, function, position).is_some())
            .collect();
        let mut passed_arguments = self.passed_arguments(&passed, arguments, span, out)?;
        let values = &mut passed_arguments.values;
        let bounds: Vec<&TraitRef> = parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&function.generics.bounds)
            .collect();
        self.built_arguments(values, arguments, function, &bounds, span, out)?;
        self.lent_objects(values, arguments, function, span, out)?;
        let signature = Callee {
            parent,
            own: &function.generics,
            params: function.parameter_types(),
            output: &function.output,
        };
        let argument_types: Vec<&Type> = arguments.iter().map(|argument| &argument.ty).collect();
        self.handed_callables(
            values,
            &argument_types,
            &signature,
            &call.type_arguments,
            span,
            out,
        )?;
        values.extend(witnesses);
        // A function of a module or of a type's own impl is handed its const arguments and the
        // layouts it needs; a member of a witness, what any call of the trait's method it meets
        // hands it, which the call's site hands after what the function needs.
        match owner {
            Owner::Module | Owner::Inherent(_) => {
                values.extend(self.const_arguments(&call.const_arguments, span, out)?);
                values.extend(self.module.handed_layouts(
                    call.layouts,
                    &self.module.needed_layouts(symbol),
                    span,
                )?);
            }
            Owner::TraitImpl(implementation) => {
                let trait_symbol = implementation.trait_ref.as_ref().and_then(|trait_ref| {
                    match trait_ref.trait_id {
                        TraitId::User(trait_symbol) => Some(trait_symbol),
                        TraitId::Std(_) => None,
                    }
                });
                if let Some(trait_symbol) = trait_symbol {
                    values.extend(self.member_required(trait_symbol, symbol, call, span)?);
                }
                values.extend(self.const_arguments(own_consts(function, call), span, out)?);
            }
            Owner::Trait(trait_item) => {
                values.extend(self.member_required(trait_item.symbol, symbol, call, span)?);
                values.extend(self.const_arguments(own_consts(function, call), span, out)?);
            }
        }
        values.extend(drops);
        let mut arguments: Vec<_> = std::mem::take(values)
            .into_iter()
            .map(Argument::unlabelled)
            .collect();
        // The callee takes a location where it tracks its caller; a call that hands one to a
        // function that does not, as `Into` does on its way to a `from` that does not, hands it
        // to nothing.
        let takes_caller = function.caller.tracks();
        if !takes_caller {
            self.caller_consumed |= call.caller.is_some();
        }
        if let Some(caller) = call.caller.filter(|_| takes_caller) {
            let label = match owner {
                Owner::TraitImpl(implementation)
                    if implementation
                        .trait_ref
                        .as_ref()
                        .is_some_and(|trait_ref| matches!(trait_ref.trait_id, TraitId::Std(_))) =>
                {
                    Some("at".to_owned())
                }
                Owner::Module | Owner::Inherent(_) | Owner::TraitImpl(_) | Owner::Trait(_) => None,
            };
            arguments.push(Argument {
                label,
                value: self.caller_location(caller, span)?,
            });
        }
        let called = callee.call_with(arguments).tried();
        self.finish_passed(passed_arguments, called, output, span, out)
    }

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
        let passed: Vec<bool> = (0..arguments.len())
            .map(|position| crate::items::inout::requirement_place(declared, position).is_some())
            .collect();
        let mut passed_arguments = self.passed_arguments(&passed, arguments, span, out)?;
        let values = &mut passed_arguments.values;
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
        };
        let argument_types: Vec<&Type> = arguments.iter().map(|argument| &argument.ty).collect();
        self.handed_callables(
            values,
            &argument_types,
            &signature,
            &call.type_arguments,
            span,
            out,
        )?;
        values.extend(
            self.module
                .proof_witnesses(declared.generics.bounds.iter(), own, span)?,
        );
        // What the method's own type parameters build that the impl meeting it sorts by, then
        // the values of its own const parameters.
        values.extend(self.module.handed_layouts(
            call.layouts,
            &self.module.required_layouts(method),
            span,
        )?);
        values.extend(self.const_arguments(&call.const_arguments, span, out)?);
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
        self.finish_passed(passed_arguments, called, output, span, out)
    }

    /// What a direct call of `function`, which meets a method of the trait `trait_symbol`, hands
    /// it for what any call of the method hands: what the call's site hands after the layouts
    /// `function` needs itself.
    fn member_required(
        &self,
        trait_symbol: SymbolId,
        function: SymbolId,
        call: &Call,
        span: SpanId,
    ) -> Option<Vec<SwiftExpression>> {
        let required = self.module.met_required(trait_symbol, function);
        if required.is_empty() {
            return Some(Vec::new());
        }
        let Some(site) = call.layouts else {
            self.module.error(
                span,
                "rydshift: a call of what meets a trait's method without the layouts the method's calls hand",
            );
            return None;
        };
        let own = self.module.needed_layouts(function).len();
        let handed = self.module.site_layouts(site, span)?;
        self.module
            .handed_from(handed.get(own..).unwrap_or_default(), &required, span)
    }

    /// The name the crate gives `symbol`.
    pub(crate) fn symbol_name(&self, symbol: SymbolId, span: SpanId) -> Option<String> {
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

/// The const arguments `call` hands `function`'s own const parameters, after those of its impl
/// or its trait.
fn own_consts<'call>(function: &Function, call: &'call Call) -> &'call [ConstArgument] {
    let own = function
        .generics
        .params
        .iter()
        .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
        .count();
    call.const_arguments
        .get(call.const_arguments.len().saturating_sub(own)..)
        .unwrap_or_default()
}
