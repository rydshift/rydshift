//! Rust places used while matching patterns.

use oxc_ast::ast::{AssignmentTarget, Expression as JsExpression};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::pattern::ReferenceMutability;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::expressions::program_callables::references::FieldPlace;
use super::js::Param as JsParam;
use super::runtime::RuntimeValue;
use super::runtime::dynamic::DynField;
use super::runtime::javascript::{ReferenceField, std_field_member};
use super::runtime::vec::VecMethod;
use super::types::boxed::boxed_mutable_reference;
use super::{TsCodegen, index_number};
use crate::index::CrateIndex;

#[derive(Clone, Debug)]
pub(super) enum PatternPlace {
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
}

#[derive(Clone, Debug)]
pub(super) struct Given {
    place: FieldPlace,
    ty: Type,
    span: SpanId,
}

#[derive(Clone, Debug)]
pub(super) enum PatternIndex {
    Number(usize),
    SliceNumber(usize),
    FromEnd(usize),
}

#[derive(Clone, Debug)]
pub(super) struct Payload {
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
    pub(super) fn of_scrutinee(codegen: &TsCodegen<'_, '_>, scrutinee: &Expression) -> Self {
        let matched = if let ExpressionKind::Copy { operand, .. } = &scrutinee.kind {
            operand
        } else {
            scrutinee
        };
        Self::of_expression(codegen, matched)
    }

    pub(super) fn of_expression(codegen: &TsCodegen<'_, '_>, expression: &Expression) -> Self {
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
                // A struct that holds a trait object is the data of its pair, and the trait
                // object a pair of its own, which is made, not placed.
                Some(key) => match codegen.unsized_field(base.ty.peel_references()) {
                    None => Self::of_expression(codegen, base).field(key).given(
                        codegen,
                        FieldPlace {
                            symbol: *symbol,
                            variant: *variant,
                            field: *field,
                        },
                        &expression.ty,
                        expression.span,
                    ),
                    Some(unsized_field) if unsized_field == expression.ty => {
                        Self::temporary(codegen, expression)
                    }
                    Some(_) => Self::of_expression(codegen, base)
                        .field(DynField::Data.as_str())
                        .field(key),
                },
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
                        codegen.index,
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
        let value = codegen.compile_expr(expression);
        codegen.push(codegen.js.let_decl(
            &name,
            Some(codegen.compile_type(&expression.ty)),
            Some(value),
            false,
        ));
        Self::Local(name)
    }

    pub(super) fn field(self, key: impl Into<String>) -> Self {
        Self::Field(Box::new(self), key.into())
    }

    /// The field `place` this is, of type `ty` where it is matched, as it is read there.
    pub(super) fn given(
        self,
        codegen: &TsCodegen<'_, '_>,
        place: FieldPlace,
        ty: &Type,
        span: SpanId,
    ) -> Self {
        if !codegen.field_is_turned(place, ty) {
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

    pub(super) fn index(self, index: PatternIndex) -> Self {
        Self::Index(Box::new(self), index)
    }

    pub(super) fn some_payload(self, ty: Type) -> Self {
        let holding = if may_be_nullish(&ty) {
            Holding::Boxed
        } else {
            Holding::Bare
        };
        Self::SomePayload(Box::new(self), Payload { ty, holding })
    }

    pub(super) fn dereference(
        self,
        mutability: ReferenceMutability,
        pointee: &Type,
        index: &CrateIndex<'_>,
    ) -> Self {
        match mutability {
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

    pub(super) fn without_narrowing(&self) -> Self {
        match self {
            Self::Local(name) => Self::Local(name.clone()),
            Self::Field(base, key) => base.without_narrowing().field(key.clone()),
            Self::Index(base, index) => {
                Self::Index(Box::new(base.without_narrowing()), index.clone())
            }
            Self::RefValue(base) => Self::RefValue(Box::new(base.without_narrowing())),
            Self::SomePayload(base, payload) => {
                let mut payload = payload.clone();
                payload.holding = match payload.holding {
                    Holding::Bare | Holding::Unnarrowed => Holding::Unnarrowed,
                    Holding::Boxed => Holding::Boxed,
                };
                Self::SomePayload(Box::new(base.without_narrowing()), payload)
            }
            Self::ObjectDeref(base) => Self::ObjectDeref(Box::new(base.without_narrowing())),
            Self::GenericDeref(base) => Self::GenericDeref(Box::new(base.without_narrowing())),
            Self::Given(base, given) => {
                Self::Given(Box::new(base.without_narrowing()), given.clone())
            }
        }
    }

    fn narrows(&self) -> bool {
        match self {
            Self::Local(_) => true,
            Self::Field(base, _) | Self::RefValue(base) | Self::ObjectDeref(base) => base.narrows(),
            Self::SomePayload(base, payload) => match payload.holding {
                Holding::Bare => base.narrows(),
                Holding::Unnarrowed | Holding::Boxed => false,
            },
            Self::Index(_, _) | Self::GenericDeref(_) | Self::Given(_, _) => false,
        }
    }

    pub(super) fn read<'a>(&self, codegen: &TsCodegen<'_, 'a>) -> JsExpression<'a> {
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
            | Self::Given(base, _) => base.target(codegen),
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
            Self::Given(base, _) => base.assign(codegen, value),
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

    pub(super) fn borrow_mut<'a>(
        &self,
        codegen: &TsCodegen<'_, 'a>,
        pointee: &Type,
    ) -> JsExpression<'a> {
        if !codegen.reference_is_boxed(pointee) {
            return self.read(codegen);
        }
        match self {
            Self::RefValue(base) | Self::GenericDeref(base) => base.read(codegen),
            Self::Field(base, key) => {
                let key = key.parse::<u32>().map_or_else(
                    |_| codegen.js.string(key),
                    |position| codegen.js.number(f64::from(position)),
                );
                codegen.js.call(
                    codegen.runtime(RuntimeValue::FieldRef),
                    [base.read(codegen), key],
                )
            }
            Self::Local(_)
            | Self::Index(_, _)
            | Self::SomePayload(_, _)
            | Self::ObjectDeref(_)
            | Self::Given(_, _) => {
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

pub(crate) fn may_be_nullish(ty: &Type) -> bool {
    match ty {
        Type::Unit
        | Type::Never
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_)
        | Type::RawPointer { .. } => true,
        Type::Reference { pointee, .. } => may_be_nullish(pointee),
        Type::Tuple(fields) => fields.is_empty(),
        Type::Std(
            StdType::Option
            | StdType::MaybeUninit
            | StdType::PhantomData
            | StdType::Stdout
            | StdType::StdoutLock
            | StdType::Stderr
            | StdType::StderrLock
            | StdType::Stdin
            | StdType::StdinLock,
            _,
        ) => true,
        Type::Std(
            StdType::Box | StdType::Pin | StdType::ManuallyDrop | StdType::UnsafeCell,
            arguments,
        ) => arguments.first().is_none_or(may_be_nullish),
        Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(_, _) => false,
    }
}
