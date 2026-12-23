//! The mutable references that pass a call: what generic code gives back, what it is lent, and
//! the callables the standard library's functions are handed.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Call, CallItem, Proof, ProofSource, TraitMethodId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::{Item, Trait, TraitMethod};
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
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
                    self.given_by_generic(called, Some(&callee.function.output), output, span)
                }
                None => called,
            },
            CallItem::TraitMethod {
                method: TraitMethodId::User(method),
                ..
            } => match self.declared_method(*method) {
                Some((_, declared)) => {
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
                self.refuse_unkept_argument(method, position, argument);
                self.requirement_ref(method, Slot::Parameter(position), &argument.ty)
            })
            .collect();
        let values = self.operands_keeping(arguments, &kept);
        let Some((_, declared)) = self.declared_method(method) else {
            return values;
        };
        let method_generics = &declared.generics;
        values
            .into_iter()
            .zip(arguments)
            .enumerate()
            .map(
                |(index, (value, argument))| match declared.params.get(index) {
                    Some(declared) => {
                        // An impl may name the type a parameter of its trait stands for, and
                        // takes one of the method's own as the method declares it.
                        let own = matches!(declared, Type::Reference { pointee, .. }
                            if matches!(&**pointee, Type::Parameter(parameter)
                                if method_generics
                                    .params
                                    .iter()
                                    .any(|param| param.id == *parameter)));
                        let value = if own {
                            self.laid_operand(value, (declared, &argument.ty), (span, index))
                        } else {
                            value
                        };
                        self.lent_references(value, Some(declared), &argument.ty, span)
                    }
                    None => value,
                },
            )
            .collect()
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
