//! Calls of the crate's functions, of its impls' methods and of its traits' methods. A call
//! passes, after its arguments, the witness of each bound of the callee's own that its proofs
//! select, then its const arguments and the layouts its site hands on, then a function that
//! drops a value of each type parameter whose values the callee may drop; a method of a trait
//! impl is called on the impl's witness, which holds the impl's. An argument the callee takes as
//! the runtime's `Owning` is handed as one (`generics/handed.rs`). A call of a trait's method on
//! the witness its proof selects is `trait_methods.rs`.

mod boxed_selves;
mod crossed_places;
mod given_objects;
mod given_within;
mod glues;
pub(super) mod handed_values;
mod handed_within;
mod kept_cows;
mod witnessed_callables;
mod witnessed_cows;
pub(super) mod trait_methods;

use crate::body::addressed_references::signatures::{Slot, calls_through};
use rydshift_ir::call::{Call, ConstArgument, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::{Code, Function};
use rydshift_ir::places::Parameter;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::generics::callables::owning_params;
use crate::generics::handed::Callee;
use crate::generics::own_bound;
use crate::index::Owner;
use crate::items::folds;
use crate::items::inout::member_place;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::substituted::substituted;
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
        let drops = self.call_drop_glues(owner, function, parent, call, span)?;
        let programs = self.module.program_callables(
            parent,
            &function.generics,
            (&call.type_arguments, None),
            &call.proofs,
            span,
        )?;
        let (mut callee, witnesses) = match owner {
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
                let mut owning = match owner {
                    Owner::Inherent(implementation) => owning_params(&implementation.generics),
                    Owner::Module | Owner::TraitImpl(_) | Owner::Trait(_) => Vec::new(),
                };
                owning.extend(owning_params(&function.generics));
                let instantiated = match owner {
                    Owner::Inherent(implementation) => Some(&implementation.generics),
                    Owner::Module | Owner::TraitImpl(_) | Owner::Trait(_) => None,
                };
                let instantiation =
                    self.module
                        .call_instantiation(function, instantiated, &call.type_arguments);
                (
                    callee,
                    self.module.call_witnesses(
                        bounds,
                        &owning,
                        call,
                        (&programs, &instantiation),
                        span,
                    )?,
                )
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
                    .filter(|bound| self.module.proof_bearing(bound))
                    .count();
                let own = call.proofs.get(parent..).unwrap_or_default();
                let layouts = self.module.called_witness_layouts(
                    implementation.symbol,
                    call.layouts,
                    span,
                )?;
                // The call proves each of the impl's bounds that bears a proof, a function trait's
                // among them, and its witness is generic at the impls of those it witnesses, as
                // the proof of an impl nests them.
                let witnessed: Vec<Proof> = implementation
                    .generics
                    .bounds
                    .iter()
                    .filter(|bound| self.module.proof_bearing(bound))
                    .zip(&call.proofs)
                    .filter(|(bound, _)| self.module.witnessed(bound))
                    .map(|(_, proof)| proof.clone())
                    .collect();
                let instantiated = Instantiated {
                    types: &call.type_arguments,
                    proofs: &witnessed,
                    consts: &call.const_arguments,
                    self_type: call.selected_self_ty.as_ref(),
                };
                let witness =
                    self.module
                        .laid_witness(implementation, instantiated, layouts, span)?;
                let member = self
                    .module
                    .called_member(function, &name, trait_ref.trait_id);
                (
                    SwiftExpression::TypeName(witness).member(&member),
                    self.module.proof_witnesses(
                        function.generics.bounds.iter(),
                        &owning_params(&function.generics),
                        own,
                        &programs,
                        span,
                    )?,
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
                        .filter(|bound| self.module.proof_bearing(bound))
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
                    .filter(|bound| self.module.proof_bearing(bound))
                    .count();
                let own = call.proofs.get(parent..).unwrap_or_default();
                (
                    SwiftExpression::TypeName(witness).member(&name),
                    self.module.proof_witnesses(
                        function.generics.bounds.iter(),
                        &owning_params(&function.generics),
                        own,
                        &programs,
                        span,
                    )?,
                )
            }
        };
        // Each place the function takes `inout` is handed as the place.
        let passed: Vec<bool> = (0..arguments.len())
            .map(|position| member_place(self.module.context, function, position).is_some())
            .collect();
        // An addressed reference is handed as its `MutRef` where the function takes one, and
        // where it is the value of one of the function's type parameters.
        let mut kept = Vec::new();
        for (position, (argument, ty)) in
            arguments.iter().zip(function.parameter_types()).enumerate()
        {
            // The function's body says what it does with the place of what its own signature
            // takes as an addressed reference.
            let taken = self.module.addressed_parameter(function, &ty)
                || self
                    .module
                    .signature_ref(function, Slot::Parameter(position), &ty);
            if taken {
                let parameter = Parameter::Function {
                    function: function.symbol,
                    position,
                };
                self.operand_parameters.push((argument, parameter));
            }
            if taken
                || (matches!(ty.as_ref(), Type::Parameter(_) | Type::Projection { .. })
                    && self.module.held_reference(&argument.ty))
            {
                kept.push(argument);
            }
        }
        let pass = |lowering: &mut Self| {
            lowering.keeping(kept, |lowering| {
                lowering.passed_arguments(&passed, arguments, span, out)
            })
        };
        // An island reads a copy of what each argument holds, where it reads no address, and an
        // impl of a function trait refuses where it reads the place of one (`called_with`).
        let copied = matches!(&function.code, Code::Island(island) if !island.reads_addresses())
            || matches!(owner, Owner::TraitImpl(implementation)
                if implementation
                    .trait_ref
                    .as_ref()
                    .is_some_and(|trait_ref| calls_through(trait_ref.trait_id)));
        let passed_arguments = if copied {
            self.unread_in(arguments, pass)
        } else {
            pass(self)
        };
        self.operand_parameters.retain(|(operand, _)| {
            !arguments
                .iter()
                .any(|argument| std::ptr::eq(*operand, argument))
        });
        let mut passed_arguments = passed_arguments?;
        let values = &mut passed_arguments.values;
        for (position, ((value, argument), ty)) in values
            .iter_mut()
            .zip(arguments)
            .zip(function.parameter_types())
            .enumerate()
        {
            *value = self.handed_value(value.clone(), function, (position, &ty), argument, span);
        }
        self.handed_apart(values, arguments, function, span, out)?;
        self.lent_objects(values, arguments, function, span, out)?;
        let signature = Callee {
            parent,
            own: &function.generics,
            params: function.parameter_types(),
            lending: &function.lending,
            output: &function.output,
            folds: match owner {
                Owner::TraitImpl(implementation) => implementation
                    .trait_ref
                    .as_ref()
                    .and_then(|trait_ref| folds::overridden(trait_ref.trait_id, &name)),
                Owner::Module | Owner::Inherent(_) | Owner::Trait(_) => None,
            },
            proofs: &call.proofs,
            named_at: match owner {
                Owner::Inherent(implementation)
                    if self.module.named_at_arguments(implementation) =>
                {
                    Some(&implementation.self_ty)
                }
                Owner::Module | Owner::Inherent(_) | Owner::TraitImpl(_) | Owner::Trait(_) => None,
            },
            selected: None,
            self_ty: None,
            given: Some(output),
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
        let deferred = &mut passed_arguments.deferred;
        let types = (argument_types.as_slice(), (function, parent, call));
        self.witnessed_values(values, types, span, (out, deferred))?;
        // An inherent impl's function the call hands a crossed iterator is named at the type as
        // the callee holds it.
        if let Some(named_at) = handed.named_at.clone() {
            callee = SwiftExpression::TypeName(named_at).member(&name);
        }
        let (mut witnesses, mut drops) = (witnesses, drops);
        self.module.with_registered(&handed.registered, || {
            self.iterated_handed(
                owner,
                (function, parent, &call.proofs),
                (&handed.iterated, &handed.held),
                (&mut witnesses, &mut drops),
                span,
            )
        })?;
        values.extend(witnesses);
        // A function of a module or of a type's own impl is handed its const arguments and the
        // layouts it needs; a member of a witness, what any call of the trait's method it meets
        // hands it, which the call's site hands after what the function needs.
        match owner {
            Owner::Module | Owner::Inherent(_) => {
                values.extend(
                    self.module
                        .const_argument_values(&call.const_arguments, span)?,
                );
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
                    values.extend(self.member_required(
                        Some(implementation.symbol),
                        trait_symbol,
                        symbol,
                        call,
                        span,
                    )?);
                }
                values.extend(
                    self.module
                        .const_argument_values(own_consts(function, call), span)?,
                );
            }
            Owner::Trait(trait_item) => {
                values.extend(self.member_required(None, trait_item.symbol, symbol, call, span)?);
                values.extend(
                    self.module
                        .const_argument_values(own_consts(function, call), span)?,
                );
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
        let called = callee.call_with(arguments);
        let called = if context.nothrow.contains(&symbol) {
            called
        } else {
            called.tried()
        };
        if context.addressed.alike(symbol.krate) {
            self.module
                .hold_alike(function.passed_references(parent, &call.type_arguments));
        }
        let called = self.given_apart(called, function, output, span, out)?;
        let called = self.given_back(called, given, span, out)?;
        let called = self.given_generic(called, function, output);
        let called = self.given_kept_cow(called, function, output, span)?;
        let called =
            self.given_witnessed_cow(called, (&function.output, &call.proofs), output, span)?;
        let called = self.objects_given(called, &function.output, output, span)?;
        self.finish_passed(passed_arguments.deferred, called, output, span, out)
    }

    /// What a direct call of `function`, which meets a method of the trait `trait_symbol`, hands
    /// it for what any call of the method hands: what the call's site hands after the impl
    /// record's layouts and those `function` needs itself.
    fn member_required(
        &self,
        implementation: Option<SymbolId>,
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
        let record = implementation.map_or(0, |implementation| {
            self.module.witness_needs(implementation).len()
        });
        let own = self.module.needed_layouts(function).len();
        let handed = self.module.site_layouts(site, span)?;
        let start = record.saturating_add(own);
        let required_handed = handed
            .get(start..start.saturating_add(required.len()))
            .unwrap_or_default();
        self.module.handed_from(required_handed, &required, span)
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
