//! The records of a trait object's impls whose methods Rust never calls: each takes the value by
//! value, and an unsized object is none, so each throws where it is called.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::TsCodegen;
use crate::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `{ method }` of an operator of a trait object of it, which Rust never calls: an operator
    /// takes its operand by value, and an unsized object is none.
    pub(super) fn unmoved_record(&self, method: TraitMethod) -> JsExpression<'a> {
        self.never_called_record(
            &[method],
            "rydshift: an operator applied to a trait object, which Rust cannot move",
        )
    }

    /// `{ get, getMut, index, indexMut }` of `SliceIndex` of an object of it, which Rust never
    /// calls, as each takes the index by value; with the glue of what it reaches where that is an
    /// element, as the record of a position carries.
    pub(super) fn slice_index_object_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let output = match &bound.trait_ref.self_ty {
            Type::TraitObject(object) => object
                .associated
                .iter()
                .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Output))
                .map(|(_, output)| output),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Host(_) => None,
        };
        let Some(output) = output else {
            self.error(
                span,
                "rydshift: a trait object without the type it binds its trait's associated type to",
            );
            return None;
        };
        let record = self.never_called_record(
            &[
                TraitMethod::SliceIndexGet,
                TraitMethod::SliceIndexGetMut,
                TraitMethod::Index,
                TraitMethod::IndexMut,
            ],
            "rydshift: a trait object's `SliceIndex` method, which Rust cannot call on an unsized value",
        );
        Some(if matches!(output, Type::Slice(_) | Type::Str) {
            record
        } else {
            self.with_associated_glue(record, StdAssociatedType::Output, output)
        })
    }

    /// `{ method, ... }`, each of which throws `message` where it is called, as Rust never calls
    /// it.
    pub(super) fn never_called_record(
        &self,
        methods: &[TraitMethod],
        message: &str,
    ) -> JsExpression<'a> {
        let js = &self.js;
        js.object(methods.iter().map(|method| {
            let thrown = js.throw_stmt(js.construct(js.ident("TypeError"), [js.string(message)]));
            (
                method.as_str().to_string(),
                js.arrow(Vec::new(), Some(js.ty_never()), vec![thrown]),
            )
        }))
    }
}
