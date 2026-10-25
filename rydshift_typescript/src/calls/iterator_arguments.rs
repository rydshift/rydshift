//! What an iterator method is handed that the runtime has to make an `Iter` of first.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::{OptionResultMethod, RuntimeValue};

impl<'a> TsCodegen<'_, 'a> {
    /// The proof of `Iterator` of `ty`, an iterator of the program's, among `impls`.
    pub(super) fn program_iterator<'p>(&self, impls: &'p [Proof], ty: &Type) -> Option<&'p Proof> {
        impls.iter().find(|bound| {
            bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                && bound.trait_ref.self_ty == *ty.peel_references()
        })
    }

    /// `value`, of type `ty`, the second `IntoIterator` a method takes, as an `Iter`: an option
    /// or a result of what it holds. A collection and an `Iter` the runtime iterates as they
    /// are, and one of the program's or generic code's is made one where it is handed over
    /// (`made_iterators`).
    pub(super) fn other_iterator(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (namespace, parts) = match ty {
            Type::Std(StdType::Option, parts) => (RuntimeValue::Option, parts),
            Type::Std(StdType::Result, parts) => (RuntimeValue::Result, parts),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => return value,
        };
        // What it holds and has not given is dropped with the iterator.
        let mut arguments = vec![value];
        let glue: Vec<_> = parts
            .iter()
            .map(|part| self.drop_function(part, span))
            .collect();
        if glue.iter().any(Option::is_some) {
            arguments.extend(
                glue.into_iter()
                    .map(|part| part.unwrap_or_else(|| js.undefined())),
            );
        }
        js.call(
            self.runtime_member(namespace, OptionResultMethod::IntoIter.as_str()),
            arguments,
        )
    }
}
