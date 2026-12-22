//! Assignment places.

mod assign;
mod storage;

use rydshift_ir::call::ProofSource;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::{ReferenceField, std_field_member};
use super::super::runtime::vec::VecMethod;
use super::super::{TsCodegen, index_number};
use super::program_callables::references::FieldPlace;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn compile_place(&self, place: &Expression) -> oxc_ast::ast::Expression<'a> {
        if let Some(standing) = self.standing_for(place) {
            return standing;
        }
        match &place.kind {
            ExpressionKind::Copy { operand: inner, .. } => self.compile_place(inner),
            ExpressionKind::Borrow { place, .. } => self.compile_place(place),
            ExpressionKind::Deref(inner) if self.generic_reference(&inner.ty) => self.js.call(
                self.runtime(RuntimeValue::Deref),
                [self.compile_expr(inner)],
            ),
            ExpressionKind::Deref(inner)
                if matches!(
                    &inner.ty,
                    Type::Reference { mutable: true, pointee }
                        if self.reference_is_boxed(pointee)
                ) =>
            {
                self.js
                    .member(self.compile_expr(inner), ReferenceField::Value.as_str())
            }
            ExpressionKind::Deref(inner) if self.celled_box_type(&inner.ty) => self
                .js
                .member(self.compile_expr(inner), ReferenceField::Value.as_str()),
            ExpressionKind::Deref(inner) => self.compile_place(inner),
            ExpressionKind::StaticMut(symbol) => self.js.member(
                self.static_cell(*symbol, place.span),
                ReferenceField::Value.as_str(),
            ),
            ExpressionKind::TupleField { base, index } => self.js.index(
                self.compile_place(base),
                self.js.number(index_number(*index)),
            ),
            ExpressionKind::Field {
                base,
                symbol,
                variant,
                field,
            } => match self.naming.fields.get(&(*symbol, *variant, *field)) {
                Some(key) => self.field_given(
                    self.js.member(self.compile_place(base), key),
                    FieldPlace {
                        symbol: *symbol,
                        variant: *variant,
                        field: *field,
                    },
                    &place.ty,
                    place.span,
                ),
                None => self.rejected(place.span, "rydshift: assignment field has no output name"),
            },
            ExpressionKind::Index {
                base,
                index,
                proof: _,
                mutable,
                caller,
            } => {
                if let Some(proof) = mutable.as_deref()
                    && matches!(
                        proof.source,
                        ProofSource::Local(_)
                            | ProofSource::EnclosingBound { .. }
                            | ProofSource::AssociatedTypeBound { .. }
                    )
                {
                    let reference =
                        self.mutable_index_reference(Some(proof), base, index, *caller, place.span);
                    return self.js.member(reference, ReferenceField::Value.as_str());
                }
                if matches!(index.ty.peel_references(), Type::Int(IntType::Usize))
                    && matches!(
                        base.ty.peel_references(),
                        Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _)
                    )
                {
                    let array = self.compile_place(base);
                    let position = self.runtime_index(self.compile_expr(index), &index.ty);
                    if self.unchecked() {
                        if matches!(
                            base.ty.peel_references(),
                            Type::Array { .. } | Type::Std(StdType::Vec, _)
                        ) {
                            return self.js.as_type(
                                self.js.index(array, position),
                                self.compile_type(&place.ty),
                            );
                        }
                        return self.js.call(
                            self.runtime_member(
                                RuntimeValue::Vec,
                                VecMethod::IndexUnchecked.as_str(),
                            ),
                            [array, position],
                        );
                    }
                    self.js.call(
                        self.runtime_member(RuntimeValue::Vec, VecMethod::Index.as_str()),
                        [array, position]
                            .into_iter()
                            .chain(self.handed_caller(*caller, place.span)),
                    )
                } else {
                    self.js.index(
                        self.compile_place(base),
                        self.runtime_index(self.compile_expr(index), &index.ty),
                    )
                }
            }
            ExpressionKind::Literal(_)
            | ExpressionKind::Item(_)
            | ExpressionKind::Static(_)
            | ExpressionKind::Function(_)
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Constant { .. }
            | ExpressionKind::TraitFunction { .. }
            | ExpressionKind::Local(_)
            | ExpressionKind::Unary { .. }
            | ExpressionKind::Cast(_)
            | ExpressionKind::Coerce { .. }
            | ExpressionKind::Binary { .. }
            | ExpressionKind::Logical { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::Call { .. }
            | ExpressionKind::CallValue { .. }
            | ExpressionKind::Closure { .. }
            | ExpressionKind::Yield(_)
            | ExpressionKind::Scope { .. }
            | ExpressionKind::Computed { .. }
            | ExpressionKind::Temporary { .. }
            | ExpressionKind::Try { .. }
            | ExpressionKind::If { .. }
            | ExpressionKind::Match { .. }
            | ExpressionKind::For { .. }
            | ExpressionKind::Loop { .. }
            | ExpressionKind::Labelled { .. }
            | ExpressionKind::Block(_)
            | ExpressionKind::Assign { .. }
            | ExpressionKind::AssignOp { .. }
            | ExpressionKind::Return(_)
            | ExpressionKind::Break { .. }
            | ExpressionKind::Continue { .. }
            | ExpressionKind::Tuple(_)
            | ExpressionKind::Array(_)
            | ExpressionKind::Repeat { .. }
            | ExpressionKind::Adt { .. }
            | ExpressionKind::StdAdt { .. }
            | ExpressionKind::StdField { .. }
            | ExpressionKind::Range { .. }
            | ExpressionKind::FormatArguments { .. }
            | ExpressionKind::IntegerCrossing { .. } => self.compile_expr(place),
        }
    }

    pub(super) fn assignment_target(
        &self,
        target: &Expression,
        span: SpanId,
    ) -> Option<oxc_ast::ast::AssignmentTarget<'a>> {
        match &target.kind {
            ExpressionKind::Copy { operand: inner, .. } => self.assignment_target(inner, span),
            ExpressionKind::Deref(inner) if self.generic_reference(&inner.ty) => {
                let reference = self.js.call(
                    self.runtime(RuntimeValue::AsRef),
                    [self.compile_expr(inner)],
                );
                Some(
                    self.js
                        .target_member(reference, ReferenceField::Value.as_str()),
                )
            }
            ExpressionKind::Deref(inner)
                if matches!(
                    &inner.ty,
                    Type::Reference { mutable: true, pointee }
                        if self.reference_is_boxed(pointee)
                ) =>
            {
                Some(
                    self.js
                        .target_member(self.compile_expr(inner), ReferenceField::Value.as_str()),
                )
            }
            ExpressionKind::Deref(inner) if self.celled_box_type(&inner.ty) => Some(
                self.js
                    .target_member(self.compile_expr(inner), ReferenceField::Value.as_str()),
            ),
            ExpressionKind::Deref(inner) => self.assignment_target(inner, span),
            ExpressionKind::Local(local) => self
                .local_name(*local)
                .map(|name| self.js.target_ident(&name)),
            ExpressionKind::TupleField { base, index } => Some(self.js.target_index(
                self.compile_place(base),
                self.js.number(index_number(*index)),
            )),
            ExpressionKind::Index {
                base,
                index,
                proof: _,
                mutable,
                caller,
            } => {
                if let Some(proof) = mutable.as_deref()
                    && matches!(
                        proof.source,
                        ProofSource::Local(_)
                            | ProofSource::EnclosingBound { .. }
                            | ProofSource::AssociatedTypeBound { .. }
                    )
                {
                    let reference =
                        self.mutable_index_reference(Some(proof), base, index, *caller, span);
                    return Some(
                        self.js
                            .target_member(reference, ReferenceField::Value.as_str()),
                    );
                }
                // On the author's word an element of an array is assigned as it is; a slice
                // may be a view of part of one, which the runtime finds the element in.
                let unchecked_array = self.unchecked()
                    && matches!(
                        base.ty.peel_references(),
                        Type::Array { .. } | Type::Std(StdType::Vec, _)
                    );
                if !unchecked_array
                    && matches!(
                        base.ty.peel_references(),
                        Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _)
                    )
                {
                    let (method, location) = if self.unchecked() {
                        (VecMethod::IndexMutUnchecked, None)
                    } else {
                        (VecMethod::IndexMut, self.handed_caller(*caller, span))
                    };
                    let reference = self.js.call(
                        self.runtime_member(RuntimeValue::Vec, method.as_str()),
                        [
                            self.compile_place(base),
                            self.runtime_index(self.compile_expr(index), &index.ty),
                        ]
                        .into_iter()
                        .chain(location),
                    );
                    Some(
                        self.js
                            .target_member(reference, ReferenceField::Value.as_str()),
                    )
                } else {
                    Some(self.js.target_index(
                        self.compile_place(base),
                        self.runtime_index(self.compile_expr(index), &index.ty),
                    ))
                }
            }
            ExpressionKind::Field {
                base,
                symbol,
                variant,
                field,
            } => match self.naming.fields.get(&(*symbol, *variant, *field)) {
                Some(key) => Some(self.js.target_member(self.compile_place(base), key)),
                None => {
                    self.error(span, "rydshift: assignment field has no output name");
                    None
                }
            },
            ExpressionKind::StdField { base, field } => match std_field_member(*field) {
                Some(member) => Some(self.js.target_member(self.compile_place(base), member)),
                None => self.assignment_target(base, span),
            },
            ExpressionKind::StaticMut(symbol) => Some(self.js.target_member(
                self.static_cell(*symbol, span),
                ReferenceField::Value.as_str(),
            )),
            ExpressionKind::Literal(_)
            | ExpressionKind::Item(_)
            | ExpressionKind::Static(_)
            | ExpressionKind::Function(_)
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Constant { .. }
            | ExpressionKind::TraitFunction { .. }
            | ExpressionKind::Unary { .. }
            | ExpressionKind::Cast(_)
            | ExpressionKind::Coerce { .. }
            | ExpressionKind::Binary { .. }
            | ExpressionKind::Logical { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::Call { .. }
            | ExpressionKind::CallValue { .. }
            | ExpressionKind::Closure { .. }
            | ExpressionKind::Yield(_)
            | ExpressionKind::Scope { .. }
            | ExpressionKind::Computed { .. }
            | ExpressionKind::Temporary { .. }
            | ExpressionKind::Try { .. }
            | ExpressionKind::If { .. }
            | ExpressionKind::Match { .. }
            | ExpressionKind::For { .. }
            | ExpressionKind::Loop { .. }
            | ExpressionKind::Labelled { .. }
            | ExpressionKind::Block(_)
            | ExpressionKind::Assign { .. }
            | ExpressionKind::AssignOp { .. }
            | ExpressionKind::Return(_)
            | ExpressionKind::Break { .. }
            | ExpressionKind::Continue { .. }
            | ExpressionKind::Borrow { .. }
            | ExpressionKind::Tuple(_)
            | ExpressionKind::Array(_)
            | ExpressionKind::Repeat { .. }
            | ExpressionKind::Adt { .. }
            | ExpressionKind::StdAdt { .. }
            | ExpressionKind::Range { .. }
            | ExpressionKind::FormatArguments { .. }
            | ExpressionKind::IntegerCrossing { .. } => {
                self.error(span, "rydshift: assignment to this place is not generated");
                None
            }
        }
    }
}
