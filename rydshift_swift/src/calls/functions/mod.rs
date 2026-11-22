//! Calls of the crate's functions, of its impls' methods and of its traits' methods. A call
//! passes, after its arguments, the witness of each bound of the callee's own that its proofs
//! select, then its const arguments and the layouts its site hands on, then a function that
//! drops a value of each type parameter whose values the callee may drop; a method of a trait
//! impl is called on the impl's witness, which holds the impl's. An argument the callee takes as
//! the runtime's `Owning` is handed as one (`generics/handed.rs`). A call of a trait's method on
//! the witness its proof selects is `trait_methods.rs`.

mod boxed_selves;
pub(super) mod trait_methods;

use rydshift_ir::call::{Call, ConstArgument, TraitId};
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
use crate::items::folds;
use crate::items::inout::member_place;
use crate::items::names::method_name;
use crate::swift::{Argument, Expression as SwiftExpression, Statement};
use crate::types::{mutable_reference_is_object, substituted};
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
        // Direct functions take drop glues; witnesses hold their impl's glues.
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
                let mut owning: Vec<_> = parent.into_iter().flat_map(owning_params).collect();
                owning.extend(owning_params(&function.generics));
                let mut drops = self.module.drop_glue_arguments(
                    params(),
                    bounds(),
                    &owning,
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
            // A method takes the drop glues declared by its requirement.
            Owner::TraitImpl(implementation) => {
                let held = type_params(&implementation.generics).count();
                let own = call.type_arguments.get(held..).unwrap_or_default();
                let parent = implementation
                    .generics
                    .bounds
                    .iter()
                    .filter(|bound| self.module.proof_bearing(bound))
                    .count();
                let own_proofs = call.proofs.get(parent..).unwrap_or_default();
                match self.module.declared_method(implementation, function) {
                    Some((trait_item, method)) => self.module.method_drop_glues(
                        trait_item,
                        &method.generics,
                        own,
                        own_proofs,
                        span,
                    )?,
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
                        if self.module.hands_own_projected(implementation, function) {
                            self.module
                                .own_projected_glues(&function.generics, own_proofs, span)?
                        } else {
                            Vec::new()
                        }
                    }
                }
            }
            // A default drops its trait's type parameters through the protocol witness, and is
            // handed the drops of its own as its requirement is.
            Owner::Trait(trait_item) => {
                let held = type_params(&trait_item.generics).count();
                let parent = trait_item
                    .generics
                    .bounds
                    .iter()
                    .filter(|bound| self.module.proof_bearing(bound))
                    .count();
                self.module.method_drop_glues(
                    trait_item,
                    &function.generics,
                    call.type_arguments.get(held..).unwrap_or_default(),
                    call.proofs.get(parent..).unwrap_or_default(),
                    span,
                )?
            }
        };
        let programs = self.module.program_callables(
            parent,
            &function.generics,
            &call.type_arguments,
            &call.proofs,
            span,
        )?;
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
                let mut owning = match owner {
                    Owner::Inherent(implementation) => owning_params(&implementation.generics),
                    Owner::Module | Owner::TraitImpl(_) | Owner::Trait(_) => Vec::new(),
                };
                owning.extend(owning_params(&function.generics));
                (
                    callee,
                    self.module
                        .call_witnesses(bounds, &owning, call, &programs, span)?,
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
                let instantiated = Instantiated {
                    types: &call.type_arguments,
                    proofs: &call.proofs,
                    consts: &call.const_arguments,
                    self_type: call.selected_self_ty.as_ref(),
                };
                let witness =
                    self.module
                        .laid_witness(implementation, instantiated, layouts, span)?;
                let member = method_name(&name, trait_ref.trait_id);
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
        let places: Vec<Option<&Type>> = (0..arguments.len())
            .map(|position| member_place(self.module.context, function, position))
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
            folds: match owner {
                Owner::TraitImpl(implementation) => implementation
                    .trait_ref
                    .as_ref()
                    .and_then(|trait_ref| folds::overridden(trait_ref.trait_id, &name)),
                Owner::Module | Owner::Inherent(_) | Owner::Trait(_) => None,
            },
            proofs: &call.proofs,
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
        let called = callee.call_with(arguments).tried();
        let called = self.given_back(called, given, span, out)?;
        let called = lent_object_given(called, &function.output, output);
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

/// `called`, a call whose function gives a value of `declared`, as the caller holds what it gives,
/// of `output`: a `&mut` of a type parameter generic code gives as a `MutRef` is the object of the
/// runtime's that the call instantiates it at, which is its own `&mut`.
fn lent_object_given(called: SwiftExpression, declared: &Type, output: &Type) -> SwiftExpression {
    if let (
        Type::Reference {
            mutable: true,
            pointee: generic,
        },
        Type::Reference {
            mutable: true,
            pointee,
        },
    ) = (declared, output)
        && matches!(**generic, Type::Parameter(_))
        && mutable_reference_is_object(pointee)
    {
        called.member("value")
    } else {
        called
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
