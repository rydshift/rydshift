//! A call of a method of a trait of the crate's, on the witness of the impl its proof selects.

use std::borrow::Cow;

use rydshift_ir::call::{Call, CallItem, ConstArgument, Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::{Generics, TraitRef};
use rydshift_ir::item::{Lending, Trait};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::boxed_selves::BoxedToward;
use crate::body::Lowering;
use crate::body::addressed_references::signatures::names_parameter;
use crate::generics::callables::{ErasedAs, ErasedOf, erased, owning_params};
use crate::generics::handed::Callee;
use crate::generics::type_params;
use crate::items::inout::declared_place;
use crate::items::objects::calls::ObjectCallSite;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// A call of a requirement on the witness of the impl a proof selects.
pub(crate) struct WitnessCall<'a> {
    pub(crate) name: String,
    pub(crate) witness: SwiftType,
    /// The method as its trait declares it: generic at `generics`, taking `params`, whose
    /// borrows outlive as `lending` says, and giving `output`.
    pub(crate) generics: &'a Generics,
    pub(crate) params: &'a [Type],
    pub(crate) lending: &'a [Lending],
    pub(crate) output: &'a Type,
    /// The trait of the crate's it is a method of, whose parameters come before its own: none
    /// for one of the standard library's.
    pub(crate) trait_item: Option<&'a Trait>,
    /// The proof of each bound the method declares.
    pub(crate) proofs: &'a [Proof],
    /// The trait's type arguments, then the method's own.
    pub(crate) type_arguments: &'a [Type],
    /// The method's own type arguments, whose drops it is handed.
    pub(crate) dropped: &'a [Type],
    pub(crate) layouts: Option<LayoutSite>,
    pub(crate) required: Vec<bool>,
    pub(crate) const_arguments: &'a [ConstArgument],
    /// What it is handed after the drops, before the caller's location.
    pub(crate) extra: Vec<SwiftExpression>,
    pub(crate) caller: Option<CallerLocation>,
    /// The type `Self` is at the call, where the trait is the crate's: a box of it the protocol
    /// takes or gives crosses where it is a callable (`boxed_selves.rs`).
    pub(crate) self_ty: Option<&'a Type>,
    /// The type the method is called on, which its signature names as `Self`, of the crate's
    /// trait or the standard library's.
    pub(crate) called_on: Option<&'a Type>,
    /// The proof of the trait, which selects the impl.
    pub(crate) receiver: Option<&'a Proof>,
}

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
        // What conforms to a protocol of Swift's itself is asked of what conforms, where no witness
        // gives it.
        if let Some((trait_id, conformance)) = self.module.asked_of_content(proof, declared) {
            let values = self.operands(arguments.iter(), out)?;
            let values = values
                .into_iter()
                .zip(arguments.iter().map(|argument| &argument.ty))
                .collect();
            return self.conformer_requirement(
                (trait_id, conformance),
                method,
                values,
                call.caller,
                span,
                out,
            );
        }
        // A trait object's vtable is the closures the object holds; a method bound of its own is
        // called on the object's witness, handed the witnesses of its bounds as through a bound.
        let vtable = matches!(proof.source, ProofSource::Vtable { .. });
        if vtable
            && !self.module.object_method_bounded(proof, method)
            && !self.module.object_trait_erases(proof)
        {
            let site = ObjectCallSite {
                caller: call.caller,
                arguments,
                output,
                span,
            };
            return self.object_call(method, proof, site, out);
        }
        let name = self.symbol_name(method, span)?;
        let witness = if vtable {
            self.module.object_witness(proof, span)?
        } else {
            self.module.witness_type(proof, span)?
        };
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
        let Some(trait_item) = trait_item else {
            self.module.error(
                span,
                "rydshift: a call of a method of a trait the crate does not have",
            );
            return None;
        };
        // The trait's type arguments come first, then the method's own, whose drops it is handed.
        let held = type_params(&trait_item.generics).count();
        let site = WitnessCall {
            name,
            witness,
            generics: &declared.generics,
            params: &declared.params,
            lending: &declared.lending,
            output: &declared.output,
            trait_item: Some(trait_item),
            proofs: own,
            type_arguments: &call.type_arguments,
            dropped: call.type_arguments.get(held..).unwrap_or_default(),
            layouts: call.layouts,
            required: self.module.required_layouts(method),
            const_arguments: &call.const_arguments,
            extra: Vec::new(),
            caller: call.caller,
            self_ty: Some(&proof.trait_ref.self_ty),
            called_on: Some(&proof.trait_ref.self_ty),
            receiver: Some(proof),
        };
        self.witness_method_call(&site, arguments, output, span, out)
    }

    /// Each of `values`, of `arguments` to a method declared to take `params`, that is a `&mut`
    /// the method holds as one of a type parameter or a projection, as generic code takes it: a
    /// mutable slice the place of its elements, and an object of the runtime's that changes in
    /// place its `MutRef`. An argument `passed` is handed as a place already.
    pub(crate) fn lent_generic_places(
        &mut self,
        values: &mut [SwiftExpression],
        (arguments, params, passed): (&[Expression], &[Type], &[bool]),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for (position, ((value, argument), param)) in
            values.iter_mut().zip(arguments).zip(params).enumerate()
        {
            if passed.get(position) == Some(&true) {
                continue;
            }
            if matches!(argument.ty.peel_references(), Type::Slice(_)) {
                *value = self.laid_operand(value.clone(), span, position);
            }
            self.lend_generic_place(value, (&argument.ty, param), span, out)?;
        }
        Some(())
    }

    /// A call of the requirement `site` names on its witness: its arguments as the requirement
    /// takes them, then the witnesses of the method's own bounds, the layouts and the values of
    /// the const parameters it is handed, the drops of its own type parameters and the caller's
    /// location.
    pub(crate) fn witness_method_call(
        &mut self,
        site: &WitnessCall<'_>,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let passed: Vec<bool> = (0..arguments.len())
            .map(|position| declared_place(site.params, site.lending, position).is_some())
            .collect();
        // An addressed reference is handed as its `MutRef` where the requirement takes a type
        // parameter's value, or a shared reference to one.
        let kept = arguments
            .iter()
            .zip(site.params)
            .filter(|(argument, declared)| {
                self.module.refuse_unkept(declared, &argument.ty, span);
                self.module.keep_required(declared, &argument.ty);
                if let Some(trait_item) = site.trait_item {
                    self.module
                        .refuse_apart(trait_item, declared, &argument.ty, span);
                }
                let kept = names_parameter(declared)
                    || site
                        .trait_item
                        .is_some_and(|item| self.module.kept_requirement(item, declared));
                kept && self.module.held_reference(&argument.ty)
            })
            .map(|(argument, _)| argument)
            .collect::<Vec<&Expression>>();
        let kept_at: Vec<bool> = arguments
            .iter()
            .map(|argument| kept.iter().any(|kept| std::ptr::eq(*kept, argument)))
            .collect();
        let mut passed_arguments = self.keeping(kept, |lowering| {
            lowering.passed_arguments(&passed, arguments, span, out)
        })?;
        self.lent_generic_places(
            &mut passed_arguments.values,
            (arguments, site.params, &passed),
            span,
            out,
        )?;
        let argument_types: Vec<&Type> = arguments.iter().map(|argument| &argument.ty).collect();
        self.plain_selves(
            &mut passed_arguments.values,
            (site.receiver, site.params),
            (&argument_types, &kept_at),
            span,
        );
        self.witnessed_method_cows(
            &mut passed_arguments.values,
            (&argument_types, site.params, site.generics),
            site.proofs,
            span,
        );
        let declared: Vec<&Type> = site.params.iter().collect();
        self.lent_within_cows(
            &mut passed_arguments.values,
            (&argument_types, &declared, site.proofs),
            span,
            (out, &mut passed_arguments.deferred),
        )?;
        let values = &mut passed_arguments.values;
        // A box of `Self` the protocol takes is its `Box`, of the callable the body holds as one.
        if let Some(self_ty) = site.self_ty {
            for (position, param) in site.params.iter().enumerate() {
                if let Some(value) = values.get_mut(position) {
                    *value = self.boxed_selves(
                        value.clone(),
                        param,
                        self_ty,
                        BoxedToward::Protocol,
                        span,
                    )?;
                }
            }
        }
        let parent = site.trait_item.map(|trait_item| &trait_item.generics);
        let signature = Callee {
            parent,
            own: site.generics,
            params: site.params.iter().map(Cow::Borrowed).collect(),
            lending: site.lending,
            output: site.output,
            folds: None,
            proofs: site.proofs,
            named_at: None,
            selected: site.receiver,
            self_ty: site.called_on,
            given: Some(output),
        };
        let handed = self.handed_callables(
            values,
            &argument_types,
            &signature,
            site.type_arguments,
            span,
            out,
        )?;
        passed_arguments.deferred.extend(handed.deferred);
        let given = handed.given;
        // A parameter of the trait its bounds take as a function is one in the requirement too,
        // whose bounds of its own are proved of what it is taken as.
        let context: Vec<&TraitRef> = site
            .trait_item
            .into_iter()
            .flat_map(|trait_item| &trait_item.generics.bounds)
            .collect();
        let mut owning = owning_params(site.generics);
        owning.extend(site.trait_item.into_iter().flat_map(|trait_item| {
            erased(&trait_item.generics, ErasedOf::Parent)
                .into_iter()
                .filter(|erased| erased.held == ErasedAs::Owning)
                .map(|erased| erased.param)
        }));
        let mut witnesses = self.module.proof_witnesses_within(
            site.generics.bounds.iter(),
            &context,
            &owning,
            site.proofs,
            &handed.programs,
            span,
        )?;
        let own_bounds: Vec<&TraitRef> = site.generics.bounds.iter().collect();
        self.module.with_registered(&handed.registered, || {
            self.module.crossed_iterator_witnesses(
                &handed.iterated,
                (&own_bounds, site.proofs),
                &mut witnesses,
                span,
            )
        })?;
        values.extend(witnesses);
        // What the method's own type parameters build that the impl meeting it sorts by, then
        // the values of its own const parameters.
        values.extend(
            self.module
                .handed_layouts(site.layouts, &site.required, span)?,
        );
        values.extend(
            self.module
                .const_argument_values(site.const_arguments, span)?,
        );
        let mut glues = match site.trait_item {
            Some(trait_item) => self.module.method_drop_glues(
                trait_item,
                site.generics,
                site.dropped,
                site.proofs,
                span,
            )?,
            None => {
                self.module
                    .standard_drop_glues(site.generics, site.dropped, site.proofs, span)?
            }
        };
        let trait_bounds = site
            .trait_item
            .into_iter()
            .flat_map(|trait_item| &trait_item.generics.bounds);
        self.module.crossed_iterator_glues(
            &handed.held,
            type_params(site.generics),
            trait_bounds.chain(&site.generics.bounds),
            |param| Some(param.clone()),
            &mut glues,
        );
        values.extend(glues);
        values.extend(site.extra.iter().cloned());
        if let Some(caller) = site.caller {
            values.push(self.caller_location(caller, span)?);
        }
        let called = SwiftExpression::TypeName(site.witness.clone())
            .member(&site.name)
            .call(std::mem::take(values))
            .tried();
        let called = self.given_back(called, given, span, out)?;
        let called = self.given_method_cow(
            called,
            (site.output, site.generics, site.proofs),
            output,
            span,
        )?;
        let called = match site.self_ty {
            Some(self_ty) => {
                self.boxed_selves(called, site.output, self_ty, BoxedToward::Body, span)?
            }
            None => called,
        };
        self.finish_passed(passed_arguments.deferred, called, output, span, out)
    }
}
