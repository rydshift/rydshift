//! The mutable references that pass a call: what generic code gives back, what it is lent, and
//! the callables the standard library's functions are handed.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, CallItem, Proof, ProofSource, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::generics::Generics;
use rydshift_ir::item::{Function, Item, Trait, TraitMethod};
use rydshift_ir::places::{cow_borrowed, generic_cow};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::addressed::generic_pointee;
use super::super::addressed::signatures::Slot;

impl<'a> TsCodegen<'_, 'a> {
    /// `called`, what `call` gives back as `output`, as this code holds it: a reference generic
    /// code made is what the callee declares of a type parameter, or what an impl's method gives
    /// for an associated type.
    pub(super) fn given_back(
        &self,
        called: JsExpression<'a>,
        call: &Call,
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        match &call.item {
            CallItem::Function(symbol) => match self.index.function(*symbol) {
                Some(callee) => {
                    let function = callee.function;
                    let declared = &function.output;
                    let kept = self.signature_ref(function, Slot::Output, declared);
                    let called = self.given_as_value(called, kept, (declared, output));
                    let called =
                        self.given_by_function(called, function, &call.proofs, output, span);
                    self.given_by_generic(called, Some(declared), output, span)
                }
                None => called,
            },
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => match self.declared_method(*method) {
                Some((_, declared)) => {
                    let own = call.proofs.get(1..).unwrap_or_default();
                    let called = self.given_method_cow(called, (*method, own), output, span);
                    self.given_by_generic(called, Some(&declared.output), output, span)
                }
                None => called,
            },
            CallItem::TraitMethod {
                method: TraitMethodId::Std(_),
                ..
            } => {
                if call.proofs.iter().any(reaches_program) {
                    self.given_by_generic(called, None, output, span)
                } else {
                    called
                }
            }
            // The body a future runs may be generic code's.
            CallItem::Std(StdItem::Future(FutureFunction::Poll)) => {
                self.given_by_generic(called, None, output, span)
            }
            // The standard library's functions give what they are handed and what the callables
            // they are handed give, each held as this code holds it.
            CallItem::Std(_) | CallItem::Host(_) => called,
        }
    }

    /// `called`, what a call of `function` at `span` gives as `output`, with each `Cow` in it as this
    /// code holds one.
    pub(in crate::expressions) fn given_by_function(
        &self,
        called: JsExpression<'a>,
        function: &Function,
        proofs: &[Proof],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let declared = &function.output;
        let kept = self.signature_ref(function, Slot::Output, declared);
        let called = self.given_apart(called, (function, kept), output, span);
        let called = self.given_kept_cow(called, function, output);
        self.given_witnessed_cow(called, (declared, proofs), output, span)
    }

    /// `called`, what a call gives as `output` of what its function declares `declared`, a reference to
    /// a type parameter's value whose place the function has `kept`, as the value where this code
    /// keeps no place of one.
    fn given_as_value(
        &self,
        called: JsExpression<'a>,
        kept: bool,
        (declared, output): (&Type, &Type),
    ) -> JsExpression<'a> {
        match (declared, output) {
            (
                Type::Reference {
                    mutable: false,
                    pointee: declared,
                },
                Type::Reference { pointee, .. },
            ) if kept
                && generic_pointee(declared)
                && !generic_pointee(pointee)
                && !self.addressed_pointee(pointee)
                && !matches!(**pointee, Type::Slice(_) | Type::TraitObject(_)) =>
            {
                self.js.call(self.runtime(RuntimeValue::Deref), [called])
            }
            _ => called,
        }
    }

    /// The operands of a call of the trait method `method`, what each lends turned back as the
    /// call ends.
    pub(in crate::expressions) fn method_arguments(
        &self,
        method: SymbolId,
        arguments: &[&Expression],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        // An addressed reference the trait declares of a type parameter is handed as its `Ref`.
        let kept: Vec<bool> = arguments
            .iter()
            .enumerate()
            .map(|(position, argument)| {
                self.refuse_unkept_argument(method, position, (&argument.ty, argument.span));
                self.requirement_ref(method, Slot::Parameter(position), &argument.ty)
            })
            .collect();
        let values = self.operands_keeping(arguments, &kept);
        let Some((_, declared)) = self.declared_method(method) else {
            return values;
        };
        values
            .into_iter()
            .zip(arguments)
            .enumerate()
            .map(
                |(index, (value, argument))| match declared.params.get(index) {
                    Some(taken) => {
                        let value = self.laid_method_operand(
                            value,
                            &declared.generics,
                            (taken, &argument.ty),
                            (span, index),
                        );
                        self.lent_references(value, Some(taken), &argument.ty, span)
                    }
                    None => value,
                },
            )
            .collect()
    }

    /// `value`, of `handed`, laid out at `site` where a method of `generics` declares it `declared`, a
    /// reference to one of its own type parameters: an impl takes that as the method declares it,
    /// and may name the type a parameter of its trait stands for.
    fn laid_method_operand(
        &self,
        value: JsExpression<'a>,
        generics: &Generics,
        (declared, handed): (&Type, &Type),
        site: (SpanId, usize),
    ) -> JsExpression<'a> {
        let own = matches!(declared, Type::Reference { pointee, .. }
            if matches!(&**pointee, Type::Parameter(parameter)
                if generics.params.iter().any(|param| param.id == *parameter)));
        if own {
            self.laid_operand(value, (declared, handed), site)
        } else {
            value
        }
    }

    /// `values`, each a parameter of `handed` of the function a trait's `method` is made at `span`,
    /// as the record `proof` makes takes them, `proofs` those of the method's own bounds.
    pub(in crate::expressions) fn method_value_arguments(
        &self,
        values: Vec<JsExpression<'a>>,
        (proof, method, proofs): (&Proof, SymbolId, &[Proof]),
        handed: &[&Type],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let Some((_, declared)) = self.declared_method(method) else {
            return values;
        };
        let mut values: Vec<_> = values
            .into_iter()
            .zip(handed)
            .enumerate()
            .map(|(position, (value, handed))| {
                self.refuse_unkept_argument(method, position, (handed, span));
                let slot = Slot::Parameter(position);
                // The value's caller hands the place of a reference its type keeps one of.
                if self.addressed_reference(handed) && !self.requirement_ref(method, slot, handed) {
                    return self.js.call(self.runtime(RuntimeValue::Deref), [value]);
                }
                match declared.params.get(position) {
                    Some(taken) => self.laid_method_operand(
                        value,
                        &declared.generics,
                        (taken, handed),
                        (span, position),
                    ),
                    None => value,
                }
            })
            .collect();
        self.plain_selves(&mut values, (proof, method), handed, span);
        self.witnessed_method_cows(&mut values, (method, handed), proofs, span);
        values
    }

    /// The method `method` of a trait of the crate's, with the trait.
    pub(in crate::expressions) fn declared_method(
        &self,
        method: SymbolId,
    ) -> Option<(&Trait, &TraitMethod)> {
        match self.index.item_of(method)? {
            Item::Trait(declaration) => declaration
                .methods
                .iter()
                .find(|declared| declared.symbol == method)
                .map(|declared| (declaration, declared)),
            Item::Adt(_)
            | Item::TypeAlias(_)
            | Item::Constant(_)
            | Item::Function(_)
            | Item::Impl(_) => None,
        }
    }

    /// Notes each callable written as an argument of `call`, where the standard library's own
    /// code calls it: that hands it the references the caller's values hold.
    pub(super) fn hands_standard_callables(&self, call: &Call, arguments: &[Expression]) {
        if !matches!(call.item, CallItem::Std(_)) || call.provided.is_some() {
            return;
        }
        self.standard_callables.borrow_mut().extend(
            arguments
                .iter()
                .filter(|argument| {
                    matches!(
                        argument.kind,
                        ExpressionKind::Closure { .. }
                            | ExpressionKind::Function(_)
                            | ExpressionKind::TraitFunction { .. }
                    )
                })
                .map(|argument| argument.span),
        );
    }
}

/// Whether the program's own code answers for `proof`, or for a proof it stands on.
fn reaches_program(proof: &Proof) -> bool {
    match proof.source {
        ProofSource::Local(_)
        | ProofSource::EnclosingBound { .. }
        | ProofSource::AssociatedTypeBound { .. }
        | ProofSource::Vtable { .. } => true,
        ProofSource::Standard
        | ProofSource::Builtin
        | ProofSource::TypeName(_)
        | ProofSource::HandedTypeName(_)
        | ProofSource::TypeIdentity(_)
        | ProofSource::HandedTypeIdentity(_)
        | ProofSource::Platform
        | ProofSource::OpaqueZip => proof.nested.iter().any(reaches_program),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// Each of `values`, of `arguments`' types to `method` at the call at `span`, handed as `Self` to the
    /// impl `proof` selects where that impl is generic over what a `Cow` borrows: a `Cow` whose
    /// borrow keeps where what it borrows lies as the `Cow` of the value, or as the impl's `Cow`
    /// where it keeps the place too. One handed as its `Ref` keeps its place.
    pub(in crate::expressions) fn plain_selves(
        &self,
        values: &mut [JsExpression<'a>],
        (proof, method): (&Proof, SymbolId),
        arguments: &[&Type],
        span: SpanId,
    ) {
        let ProofSource::Local(symbol) = proof.source else {
            return;
        };
        let (Some(implementation), Some((_, declared))) = (
            self.index.implementation_of(symbol),
            self.declared_method(method),
        ) else {
            return;
        };
        let own = &implementation.self_ty;
        for (position, ((value, handed_ty), declared)) in values
            .iter_mut()
            .zip(arguments)
            .zip(&declared.params)
            .enumerate()
        {
            let declared = declared.replaced(&|part| {
                matches!(part, Type::Parameter(parameter) if parameter.is_self).then(|| own.clone())
            });
            let kept = self.requirement_ref(method, Slot::Parameter(position), handed_ty);
            let handed = std::mem::replace(value, self.js.undefined());
            let handed = self.plain_cow(handed, &declared, handed_ty, kept);
            *value = self.kept_self_cow(handed, &declared, handed_ty, kept, (span, position));
        }
    }

    /// `value`, of `handed`, as code that declares it `declared` takes it: a `Cow` whose borrow keeps
    /// where what it borrows lies as the `Cow` of the value, where that code is generic over what a
    /// `Cow` borrows and keeps no place of what that borrows. One handed as its `Ref`, as `kept`
    /// says, keeps its place.
    pub(crate) fn plain_cow(
        &self,
        value: JsExpression<'a>,
        declared: &Type,
        handed: &Type,
        kept: bool,
    ) -> JsExpression<'a> {
        let held = cow_borrowed(handed).is_some_and(|borrowed| {
            self.addressed_reference(&Type::Reference {
                mutable: false,
                pointee: Ty::new(borrowed.clone()),
            })
        });
        let owned = match handed.peel_shared_references() {
            Type::Std(_, parts) => parts.get(1),
            _ => None,
        };
        let (Some(borrowed), Some(owned)) = (cow_borrowed(handed), owned) else {
            return value;
        };
        let keeps_param = cow_borrowed(declared).is_some_and(|param| self.addressed_pointee(param));
        if kept || !held || !generic_cow(declared) || keeps_param {
            return value;
        }
        // Inference would take the type of the borrow for what the `Cow` owns.
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Cow, "plain"),
            vec![self.compile_type(borrowed), self.compile_type(owned)],
            vec![value],
        )
    }

    /// `called`, what a call of `function` gives as `output`, where the function gives a `Cow` of
    /// one of its type parameters: where it keeps where what that borrows lies, the `Cow` this code
    /// holds, and where it keeps none but this code's `Cow` does, the function is noted as one that
    /// must, which the crate's next generation makes it.
    fn given_kept_cow(
        &self,
        called: JsExpression<'a>,
        function: &Function,
        output: &Type,
    ) -> JsExpression<'a> {
        let (Type::Std(StdType::Cow, declared), Type::Std(StdType::Cow, given)) =
            (&function.output, output)
        else {
            return called;
        };
        let (Some(param @ Type::Parameter(_)), [borrowed, owned]) =
            (declared.first(), given.as_slice())
        else {
            return called;
        };
        if !self.addressed.alike(function.symbol.krate) || !self.addresses_signature(function) {
            return called;
        }
        if !self.addressed_pointee(param) {
            // A slice keeps its place by its row, which `addressed_pointee` does not count.
            if self.addressed.own().holds(borrowed) {
                self.addresses
                    .borrow_mut()
                    .through(param.clone(), param.clone());
            }
            return called;
        }
        // The function holds what it borrows as it was handed it: a `Ref`, or an object, which
        // lies in itself.
        if self.addressed_pointee(borrowed) {
            return self.js.as_type(called, self.compile_type(output));
        }
        // What the `Cow` borrows is named as the call names the type parameter.
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Cow, "plainGiven"),
            vec![
                self.generic_argument_type(borrowed),
                self.compile_type(owned),
            ],
            vec![called],
        )
    }
}
