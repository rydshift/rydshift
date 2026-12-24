//! Rust places used while matching patterns.

mod narrowing;
pub(crate) mod nullish;

use oxc_ast::ast::{AssignmentTarget, Expression as JsExpression};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::pattern::ReferenceMutability;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::expressions::program_callables::references::FieldPlace;
use crate::js::Param as JsParam;
use crate::place::nullish::may_be_nullish;
use crate::runtime::RuntimeValue;
use crate::runtime::javascript::{ReferenceField, std_field_member};
use crate::runtime::option_result::OptionResultMethod;
use crate::runtime::vec::VecMethod;
use crate::types::boxed::boxed_mutable_reference;
use crate::{TsCodegen, index_number};

#[derive(Clone, Debug)]
pub(crate) enum PatternPlace {
    Local(String),
    Field(Box<PatternPlace>, String),
    Index(Box<PatternPlace>, PatternIndex),
    RefValue(Box<PatternPlace>),
    SomePayload(Box<PatternPlace>, Payload),
    ObjectDeref(Box<PatternPlace>),
    GenericDeref(Box<PatternPlace>),
    /// A field its struct declares of a type parameter, which any code may have written, read
    /// as code that names its type holds it.
    Given(Box<PatternPlace>, Given),
    /// An addressed reference held as the value it refers to, not as the `Ref` of its place
    /// (`expressions/addressed`).
    Valued(Box<PatternPlace>),
}

#[derive(Clone, Debug)]
pub(crate) struct Given {
    place: FieldPlace,
    ty: Type,
    span: SpanId,
}

#[derive(Clone, Debug)]
pub(crate) enum PatternIndex {
    Number(usize),
    SliceNumber(usize),
    FromEnd(usize),
}

#[derive(Clone, Debug)]
pub(crate) struct Payload {
    ty: Type,
    holding: Holding,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Holding {
    Bare,
    Unnarrowed,
    Boxed,
}

impl PatternPlace {
    /// What a pattern is matched against: the place `scrutinee` names. A copy of a `Copy` place
    /// is the place, since what the pattern binds it copies or borrows, and a binding by mutable
    /// reference then writes the place and not a copy of it.
    pub(crate) fn of_scrutinee(codegen: &TsCodegen<'_, '_>, scrutinee: &Expression) -> Self {
        let matched = if let ExpressionKind::Copy { operand, .. } = &scrutinee.kind {
            operand
        } else {
            scrutinee
        };
        Self::of_expression(codegen, matched)
    }

    pub(crate) fn of_expression(codegen: &TsCodegen<'_, '_>, expression: &Expression) -> Self {
        if codegen.addressed_reference(&expression.ty) && !codegen.holds_addressed(expression) {
            return Self::Valued(Box::new(Self::temporary(codegen, expression)));
        }
        match &expression.kind {
            ExpressionKind::Local(local) => codegen
                .local_name(*local)
                .map_or_else(|| Self::temporary(codegen, expression), Self::Local),
            ExpressionKind::TupleField { base, index } => {
                Self::of_expression(codegen, base).index(PatternIndex::Number(*index))
            }
            ExpressionKind::StdField { base, field } => match std_field_member(*field) {
                Some(member) => Self::of_expression(codegen, base).field(member),
                None => Self::of_expression(codegen, base),
            },
            ExpressionKind::Field {
                base,
                symbol,
                variant,
                field,
            } => match codegen.naming.fields.get(&(*symbol, *variant, *field)) {
                Some(key) => Self::of_expression(codegen, base).field(key).given(
                    codegen,
                    FieldPlace {
                        symbol: *symbol,
                        variant: *variant,
                        field: *field,
                    },
                    &expression.ty,
                    expression.span,
                ),
                None => Self::temporary(codegen, expression),
            },
            ExpressionKind::Deref(inner) => {
                let base = Self::of_expression(codegen, inner);
                match &inner.ty {
                    Type::Reference { mutable, pointee } => base.dereference(
                        if *mutable {
                            ReferenceMutability::Mutable
                        } else {
                            ReferenceMutability::Shared
                        },
                        pointee,
                        codegen,
                    ),
                    Type::Unit
                    | Type::RawPointer { .. }
                    | Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Tuple(_)
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Host(_)
                    | Type::Adt(..)
                    | Type::Std(_, _) => Self::temporary(codegen, expression),
                }
            }
            ExpressionKind::Literal(_)
            | ExpressionKind::Item(_)
            | ExpressionKind::Static(_)
            | ExpressionKind::StaticMut(_)
            | ExpressionKind::Function(_)
            | ExpressionKind::Constant { .. }
            | ExpressionKind::TraitFunction { .. }
            | ExpressionKind::Unary { .. }
            | ExpressionKind::Cast(_)
            | ExpressionKind::Coerce { .. }
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Copy { .. }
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
            | ExpressionKind::Borrow { .. }
            | ExpressionKind::Return(_)
            | ExpressionKind::Break { .. }
            | ExpressionKind::Continue { .. }
            | ExpressionKind::Tuple(_)
            | ExpressionKind::Array(_)
            | ExpressionKind::Repeat { .. }
            | ExpressionKind::Adt { .. }
            | ExpressionKind::StdAdt { .. }
            | ExpressionKind::Range { .. }
            | ExpressionKind::Index { .. }
            | ExpressionKind::FormatArguments { .. }
            | ExpressionKind::IntegerCrossing { .. } => Self::temporary(codegen, expression),
        }
    }

    fn temporary(codegen: &TsCodegen<'_, '_>, expression: &Expression) -> Self {
        let name = codegen.temp("patternValue");
        // An addressed reference is matched as the `Ref` where it is one.
        let (value, ty) = if codegen.holds_addressed(expression) {
            (
                codegen.expression(expression),
                codegen.compile_type(&expression.ty),
            )
        } else if let Type::Reference { pointee, .. } = &expression.ty
            && codegen.addressed_reference(&expression.ty)
        {
            (
                codegen.compile_expr(expression),
                codegen.compile_type(pointee),
            )
        } else {
            (
                codegen.compile_expr(expression),
                codegen.compile_type(&expression.ty),
            )
        };
        codegen.push(codegen.js.let_decl(&name, Some(ty), Some(value), false));
        Self::Local(name)
    }

    /// What a pattern is matched against where `value`, `scrutinee` compiled as it is stored, was
    /// spilled to `name`.
    pub(crate) fn spilled(
        codegen: &TsCodegen<'_, '_>,
        scrutinee: &Expression,
        name: String,
    ) -> Self {
        if codegen.addressed_reference(&scrutinee.ty) && !codegen.holds_addressed(scrutinee) {
            Self::Valued(Box::new(Self::Local(name)))
        } else {
            Self::Local(name)
        }
    }

    pub(crate) fn field(self, key: impl Into<String>) -> Self {
        Self::Field(Box::new(self), key.into())
    }

    /// The field `place` this is, of type `ty` where it is matched, as it is read there.
    pub(crate) fn given(
        self,
        codegen: &TsCodegen<'_, '_>,
        place: FieldPlace,
        ty: &Type,
        span: SpanId,
    ) -> Self {
        if !codegen.field_is_turned(place, ty) && !codegen.field_is_named(place, ty) {
            return self;
        }
        Self::Given(
            Box::new(self),
            Given {
                place,
                ty: ty.clone(),
                span,
            },
        )
    }

    pub(crate) fn index(self, index: PatternIndex) -> Self {
        Self::Index(Box::new(self), index)
    }

    pub(crate) fn some_payload(self, ty: Type) -> Self {
        let holding = if may_be_nullish(&ty) {
            Holding::Boxed
        } else {
            Holding::Bare
        };
        Self::SomePayload(Box::new(self), Payload { ty, holding })
    }

    pub(crate) fn dereference(
        self,
        mutability: ReferenceMutability,
        pointee: &Type,
        codegen: &TsCodegen<'_, '_>,
    ) -> Self {
        let index = codegen.index;
        if let Self::Valued(base) = self {
            return *base;
        }
        match mutability {
            // A shared reference whose place the crate keeps is the `Ref` of that place.
            ReferenceMutability::Shared if codegen.addressed_pointee(pointee) => {
                Self::RefValue(Box::new(self))
            }
            ReferenceMutability::Shared => self,
            ReferenceMutability::Mutable
                if matches!(pointee, Type::Parameter(_) | Type::Projection { .. }) =>
            {
                Self::GenericDeref(Box::new(self))
            }
            ReferenceMutability::Mutable if boxed_mutable_reference(pointee, index) => {
                Self::RefValue(Box::new(self))
            }
            ReferenceMutability::Mutable => Self::ObjectDeref(Box::new(self)),
        }
    }

    pub(crate) fn read<'a>(&self, codegen: &TsCodegen<'_, 'a>) -> JsExpression<'a> {
        match self {
            Self::Local(name) => codegen.js.ident(name),
            Self::Field(base, key) => codegen.js.member(base.read(codegen), key),
            Self::Index(base, PatternIndex::Number(index)) => codegen
                .js
                .index(base.read(codegen), codegen.js.number(index_number(*index))),
            Self::Index(
                base,
                index @ (PatternIndex::SliceNumber(_) | PatternIndex::FromEnd(_)),
            ) => codegen.js.call(
                codegen.runtime_member(RuntimeValue::Vec, VecMethod::Index.as_str()),
                [base.read(codegen), index.expression(codegen, base)],
            ),
            Self::RefValue(base) => codegen
                .js
                .member(base.read(codegen), ReferenceField::Value.as_str()),
            Self::SomePayload(base, payload)
                if payload.holding == Holding::Bare && base.narrows() =>
            {
                base.read(codegen)
            }
            // Inferred, a payload keeps the narrowing TypeScript gives the option it is read
            // from, which a closure keeps of a local assigned once.
            Self::SomePayload(base, payload) if payload.holding == Holding::Unnarrowed => {
                codegen.js.call(
                    codegen.runtime(RuntimeValue::UnwrapSome),
                    [base.read(codegen)],
                )
            }
            Self::SomePayload(base, payload) => codegen.js.call_typed(
                codegen.runtime(RuntimeValue::UnwrapSome),
                vec![codegen.compile_type(&payload.ty)],
                [base.read(codegen)],
            ),
            Self::ObjectDeref(base) => base.read(codegen),
            Self::GenericDeref(base) => codegen
                .js
                .call(codegen.runtime(RuntimeValue::Deref), [base.read(codegen)]),
            Self::Given(base, given) => {
                codegen.field_given(base.read(codegen), given.place, &given.ty, given.span)
            }
            Self::Valued(base) => base.read(codegen),
        }
    }

    fn target<'a>(&self, codegen: &TsCodegen<'_, 'a>) -> AssignmentTarget<'a> {
        match self {
            Self::Local(name) => codegen.js.target_ident(name),
            Self::Field(base, key) => codegen.js.target_member(base.read(codegen), key),
            Self::Index(base, index) => codegen
                .js
                .target_index(base.read(codegen), index.expression(codegen, base)),
            Self::RefValue(base) => codegen
                .js
                .target_member(base.read(codegen), ReferenceField::Value.as_str()),
            Self::SomePayload(base, _)
            | Self::ObjectDeref(base)
            | Self::GenericDeref(base)
            | Self::Given(base, _)
            | Self::Valued(base) => base.target(codegen),
        }
    }

    fn assign<'a>(&self, codegen: &TsCodegen<'_, 'a>, value: JsExpression<'a>) -> JsExpression<'a> {
        match self {
            Self::Local(_)
            | Self::Field(_, _)
            | Self::Index(_, PatternIndex::Number(_))
            | Self::RefValue(_) => codegen.js.assign(self.target(codegen), value),
            Self::Index(
                base,
                index @ (PatternIndex::SliceNumber(_) | PatternIndex::FromEnd(_)),
            ) => codegen.js.call(
                codegen.runtime_member(RuntimeValue::Vec, VecMethod::SetIndex.as_str()),
                [base.read(codegen), index.expression(codegen, base), value],
            ),
            Self::SomePayload(base, _) => base.assign(
                codegen,
                codegen
                    .js
                    .call(codegen.runtime(RuntimeValue::Some), [value]),
            ),
            Self::Given(base, _) | Self::Valued(base) => base.assign(codegen, value),
            Self::ObjectDeref(base) => codegen.js.call(
                codegen.runtime(RuntimeValue::AssignInPlace),
                [base.read(codegen), value],
            ),
            Self::GenericDeref(base) => codegen.js.call(
                codegen.runtime(RuntimeValue::AssignThrough),
                [base.read(codegen), value],
            ),
        }
    }

    pub(crate) fn borrow_mut<'a>(
        &self,
        codegen: &TsCodegen<'_, 'a>,
        pointee: &Type,
    ) -> JsExpression<'a> {
        if !codegen.reference_is_boxed(pointee) {
            return self.read(codegen);
        }
        if let Self::GenericDeref(base) = self {
            return base.read(codegen);
        }
        if let Some(reference) = self.reference(codegen) {
            return reference;
        }
        let replacement = codegen.temp("value");
        let closure_place = self.without_narrowing();
        let getter = codegen
            .js
            .arrow_expr(Vec::new(), closure_place.read(codegen));
        let setter = codegen.js.arrow_expr(
            vec![JsParam {
                name: replacement.clone(),
                ty: Some(codegen.compile_type(pointee)),
                optional: false,
            }],
            closure_place.assign(codegen, codegen.js.ident(&replacement)),
        );
        codegen
            .js
            .call(codegen.runtime(RuntimeValue::Ref), [getter, setter])
    }

    /// The reference object of the place, made of what holds it as it is now: what it is read from
    /// is narrowed here and would not be in a closure. None for a place that is a local's.
    fn reference<'a>(&self, codegen: &TsCodegen<'_, 'a>) -> Option<JsExpression<'a>> {
        let field = |base: &Self, key| {
            codegen.js.call(
                codegen.runtime(RuntimeValue::FieldRef),
                [base.read(codegen), key],
            )
        };
        match self {
            Self::RefValue(base) => Some(base.read(codegen)),
            Self::Field(base, key) => Some(field(
                base,
                key.parse::<u32>().map_or_else(
                    |_| codegen.js.string(key),
                    |position| codegen.js.number(f64::from(position)),
                ),
            )),
            Self::Index(base, PatternIndex::Number(index)) => {
                Some(field(base, codegen.js.number(index_number(*index))))
            }
            // The pattern has found the slice as long as its elements need it to be.
            Self::Index(
                base,
                index @ (PatternIndex::SliceNumber(_) | PatternIndex::FromEnd(_)),
            ) => Some(codegen.js.call(
                codegen.runtime_member(RuntimeValue::Vec, "indexMutUnchecked"),
                [base.read(codegen), index.expression(codegen, base)],
            )),
            Self::SomePayload(base, payload) => Some(codegen.js.call_typed(
                codegen.runtime_member(
                    RuntimeValue::Option,
                    OptionResultMethod::PayloadRef.as_str(),
                ),
                vec![codegen.compile_type(&payload.ty)],
                [base.reference(codegen)?],
            )),
            Self::Given(base, given) => {
                let held = codegen.temp("value");
                let mapping = codegen.js.arrow_expr(
                    vec![JsParam {
                        name: held.clone(),
                        ty: None,
                        optional: false,
                    }],
                    codegen.field_given(
                        codegen.js.ident(&held),
                        given.place,
                        &given.ty,
                        given.span,
                    ),
                );
                Some(codegen.js.call(
                    codegen.runtime(RuntimeValue::MappedRef),
                    [base.reference(codegen)?, mapping],
                ))
            }
            Self::Local(_) | Self::ObjectDeref(_) | Self::GenericDeref(_) | Self::Valued(_) => None,
        }
    }
}

impl PatternIndex {
    fn expression<'a>(&self, codegen: &TsCodegen<'_, 'a>, base: &PatternPlace) -> JsExpression<'a> {
        match self {
            Self::Number(index) => codegen.js.number(index_number(*index)),
            Self::SliceNumber(index) => codegen.js.number(index_number(*index)),
            Self::FromEnd(count) => codegen.js.binary(
                codegen.js.member(base.read(codegen), "length"),
                oxc_ast::ast::BinaryOperator::Subtraction,
                codegen.js.number(index_number(*count)),
            ),
        }
    }
}
