//! The record of another trait of a value of the program's that generic code takes as a
//! function: generic code holds the function made of the value, so each member reads the value
//! that function holds, and a member that makes a value of the type gives back the function made
//! of it.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{Call, Proof, ProofSource, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::super::TsCodegen;
use super::super::super::names::value_case;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::ClosureMethod;
use super::super::super::runtime::trait_records::TraitMethod;

/// Whether `trait_id` is one of the function traits, which the function itself is called by.
fn function_trait(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
    )
}

impl<'a> TsCodegen<'_, 'a> {
    /// `record`, of `proof`, as generic code `call` hands a value of the program's as a function
    /// is handed it: one that reads the value, where `proof` is of another trait of that type.
    pub(crate) fn held_callable_record(
        &self,
        record: JsExpression<'a>,
        proof: &Proof,
        call: &Call,
        span: SpanId,
    ) -> JsExpression<'a> {
        let held = proof.trait_ref.self_ty.peel_references();
        let converted = !function_trait(proof.trait_ref.trait_id)
            && matches!(held, Type::Adt(..))
            && call.proofs.iter().any(|other| {
                function_trait(other.trait_ref.trait_id)
                    && matches!(other.source, ProofSource::Local(_))
                    && other.trait_ref.self_ty.peel_references() == held
            });
        if !converted {
            return record;
        }
        let js = &self.js;
        let remake = self.callable_remake(held, call, span);
        let remaking = self
            .remaking_members(proof, held)
            .into_iter()
            .map(|member| js.string(&member));
        // The record reads what the function holds, so it is the function's record, which its
        // type as the value's does not say.
        JsExpression::new_ts_as_expression(
            SPAN,
            js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::HeldRecord.as_str()),
                [record, remake, js.array(remaking)],
            ),
            js.ty_never(),
            js,
        )
    }

    /// The members of the record `proof` proves for `held`, a type of the program's, that make a
    /// value of it: a clone, a default, a conversion into it, a sum or a product of it, and an
    /// operator whose impl gives it as its output.
    fn remaking_members(&self, proof: &Proof, held: &Type) -> Vec<String> {
        let trait_id = proof.trait_ref.trait_id;
        let gives_held = || {
            let ProofSource::Local(symbol) = proof.source else {
                return false;
            };
            self.index
                .implementation_of(symbol)
                .is_some_and(|implementation| {
                    implementation.associated_types.iter().any(|associated| {
                        associated.id == AssociatedTypeId::Std(StdAssociatedType::Output)
                            && associated.ty == *held
                    })
                })
        };
        let made = match trait_id {
            TraitId::Std(StdTrait::Clone) => Some(TraitMethod::Clone),
            TraitId::Std(StdTrait::Default) => Some(TraitMethod::Default),
            TraitId::Std(StdTrait::From) => Some(TraitMethod::From),
            TraitId::Std(StdTrait::FromIterator) => Some(TraitMethod::FromIter),
            TraitId::Std(StdTrait::Sum) => Some(TraitMethod::Sum),
            TraitId::Std(StdTrait::Product) => Some(TraitMethod::Product),
            TraitId::Std(StdTrait::Binary(op)) if gives_held() => TraitMethod::of_binary(op),
            TraitId::Std(StdTrait::Unary(op)) if gives_held() => Some(TraitMethod::of_unary(op)),
            TraitId::Std(_) => None,
            TraitId::User(_) => {
                return self
                    .index
                    .user_trait(trait_id)
                    .into_iter()
                    .flat_map(|trait_item| &trait_item.methods)
                    .filter(|method| {
                        matches!(&method.output, Type::Parameter(parameter) if parameter.is_self)
                    })
                    .filter_map(|method| self.krate.symbols.get(method.symbol))
                    .map(|symbol| value_case(&symbol.name))
                    .collect();
            }
        };
        made.map(|method| method.as_str().to_owned())
            .into_iter()
            .collect()
    }
}
