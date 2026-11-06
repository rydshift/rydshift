//! What an iterator method is handed that the runtime has to make an `Iter` of first.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::iterator::IteratorMethod;
use super::super::runtime::option_result::OptionResultMethod;
use rydshift_ir::symbol::SpanId;

impl<'a> TsCodegen<'_, 'a> {
    /// The proof of `Iterator` of `ty`, an iterator of the program's, among `impls`.
    pub(super) fn program_iterator<'p>(&self, impls: &'p [Proof], ty: &Type) -> Option<&'p Proof> {
        impls.iter().find(|bound| {
            bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                && bound.trait_ref.self_ty == *ty.peel_references()
        })
    }

    /// `receiver`, an iterator of type `ty`, as the runtime steps it: one of the program's, or one
    /// a bound names, wrapped by its record, which what it is beside an iterator joins, a
    /// double-ended or an exact-size one, so whatever wraps it steps it from the back and asks
    /// its length. An iterator taken by value is dropped by what wraps it.
    pub(crate) fn stepped_iterator(
        &self,
        receiver: JsExpression<'a>,
        ty: &Type,
        impls: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(bound) = self.program_iterator(impls, ty) else {
            return receiver;
        };
        let Some(record) = self.iterator_record(bound, span) else {
            return receiver;
        };
        let extensions: Vec<_> = impls
            .iter()
            .filter(|proof| {
                matches!(
                    proof.trait_ref.trait_id,
                    TraitId::Std(StdTrait::DoubleEndedIterator | StdTrait::ExactSizeIterator)
                ) && proof.trait_ref.self_ty == bound.trait_ref.self_ty
            })
            .filter_map(|proof| self.trait_record(proof, span))
            .collect();
        let record = if extensions.is_empty() {
            record
        } else {
            self.js.spread(std::iter::once(record).chain(extensions))
        };
        let glue = self.drop_function(ty);
        self.js.call(
            self.runtime_member(
                RuntimeValue::Iter,
                IteratorMethod::from_record(self.program.integers).as_str(),
            ),
            [receiver, record].into_iter().chain(glue),
        )
    }

    /// `value`, of type `ty`, the second `IntoIterator` a method takes, as an `Iter`: an option
    /// or a result of what it holds. A collection and an `Iter` the runtime iterates as they
    /// are, and one of the program's or generic code's is made one where it is handed over
    /// (`made_iterators`).
    pub(super) fn other_iterator(&self, value: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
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
        let glue: Vec<_> = parts.iter().map(|part| self.drop_function(part)).collect();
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
