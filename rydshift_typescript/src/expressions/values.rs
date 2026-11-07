//! Tuple, array and algebraic data type literals.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::adt::AdtKind;
use rydshift_ir::call::Proof;
use rydshift_ir::constructor::{StdConstructor, TaggedVariant};
use rydshift_ir::expression::{Expression, RepeatedValue};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{ArrayLength, IntType, Type};

use super::super::js::Param as JsParam;
use super::super::names::Positional;
use super::super::runtime::atomic::AtomicOrderingMember;
use super::super::runtime::collection::CollectionMethod;
use super::super::runtime::fmt::FmtMethod;
use super::super::runtime::format_spec::AlignmentName;
use super::super::runtime::javascript::{AdtField, ArrayMember, JavaScriptGlobal};
use super::super::runtime::ordering::OrderingMember;
use super::super::runtime::records::AssertKind;
use super::super::runtime::{RangeMethod, RuntimeValue, StrMethod};
use super::super::{TsCodegen, index_number};
use super::construction::AdtLiteral;

pub(super) struct AdtParts<'ir> {
    pub symbol: &'ir SymbolId,
    pub variant: &'ir usize,
    pub destructor: &'ir [Proof],
    pub fields: &'ir [(usize, Expression)],
    pub base: &'ir Option<Box<Expression>>,
    pub copied_base_fields: &'ir [usize],
    pub bound_parts: &'ir [Proof],
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn constructor(
        &self,
        symbol: SymbolId,
        variant_index: usize,
        destructor: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(adt) = self.index.adt(symbol) else {
            return self.rejected(span, "rydshift: unresolved constructor type");
        };
        let Some(definition) = self.built_fields(adt) else {
            return self.js.null();
        };
        let Some(variant) = definition.variants.get(variant_index) else {
            return self.rejected(span, "rydshift: unresolved constructor variant");
        };
        let params: Vec<_> = variant
            .fields
            .iter()
            .enumerate()
            .map(|(index, _)| JsParam {
                name: Positional::Argument.name(index),
                ty: None,
                optional: false,
            })
            .collect();
        let mut properties = Vec::new();
        if definition.kind == AdtKind::Enum {
            properties.push((
                AdtField::Tag.as_str().to_string(),
                self.js.string(&variant.name),
            ));
        }
        for (index, parameter) in params.iter().enumerate() {
            let Some(name) = self.naming.fields.get(&(symbol, variant_index, index)) else {
                self.error(span, "rydshift: unresolved constructor field");
                continue;
            };
            properties.push((name.clone(), self.js.ident(&parameter.name)));
        }
        let records = self.destructor_records(destructor, span);
        self.js.arrow_expr(
            params,
            self.js.object_with_computed(None, properties, records),
        )
    }

    pub(super) fn tuple_literal(
        &self,
        fields: &[Expression],
        expression: &Expression,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let fields: Vec<&Expression> = fields.iter().collect();
        let literal = js.array(self.operands(&fields));
        // Keeps the literal a tuple where TypeScript would infer an array.
        JsExpression::new_ts_satisfies_expression(
            SPAN,
            literal,
            self.compile_type(&expression.ty),
            js,
        )
    }

    pub(super) fn array_literal(
        &self,
        elements: &[Expression],
        expression: &Expression,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let elements: Vec<&Expression> = elements.iter().collect();
        JsExpression::new_ts_satisfies_expression(
            SPAN,
            js.array(self.operands(&elements)),
            self.compile_type(&expression.ty),
            js,
        )
    }

    pub(super) fn repeat_literal(
        &self,
        value: &Expression,
        length: &ArrayLength,
        bound_parts: &[Proof],
        each: RepeatedValue,
        expression: &Expression,
    ) -> JsExpression<'a> {
        // What makes one element, with the statements it takes, which run for each.
        let (statements, element) = match each {
            RepeatedValue::Evaluated => {
                let mut element = None;
                let statements = self.collect(|| element = Some(self.compile_expr(value)));
                let Some(element) = element else {
                    return self.rejected(expression.span, "rydshift: a repeated value is missing");
                };
                (statements, element)
            }
            RepeatedValue::Copied => {
                let compiled = self.compile_expr(value);
                let name = self.spill("repeat", compiled, &value.ty);
                let copy = self.copy_value(
                    self.js.ident(&name),
                    &value.ty,
                    bound_parts,
                    expression.span,
                );
                (Vec::new(), copy)
            }
        };
        let length = match length {
            ArrayLength::Constant(length) => match usize::try_from(*length) {
                Ok(length) => self.js.number(index_number(length)),
                Err(_) => {
                    self.error(
                        expression.span,
                        "rydshift: array repeat length does not fit an index",
                    );
                    self.js.number(0.0)
                }
            },
            // A const parameter is a `usize` as the crate holds it; a length is a number.
            ArrayLength::Parameter(parameter) => self.runtime_index(
                self.js.ident(&self.const_parameter(parameter)),
                &Type::Int(IntType::Usize),
            ),
        };
        let shape = self
            .js
            .object([(ArrayMember::Length.as_str().to_string(), length)]);
        let mapper = if statements.is_empty() {
            self.js.arrow_expr(Vec::new(), element)
        } else {
            let mut body = statements;
            body.push(self.js.ret(Some(element)));
            self.js
                .arrow(Vec::new(), Some(self.compile_type(&value.ty)), body)
        };
        self.js.call(
            self.js
                .path(&[JavaScriptGlobal::Array.as_str(), ArrayMember::From.as_str()]),
            [shape, mapper],
        )
    }

    pub(super) fn adt_literal(
        &self,
        literal: AdtParts<'_>,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let AdtParts {
            symbol,
            variant,
            destructor,
            fields,
            base,
            copied_base_fields,
            bound_parts,
        } = literal;
        self.adt(AdtLiteral {
            symbol: *symbol,
            variant_index: *variant,
            destructor,
            fields,
            base: base.as_deref(),
            copied_base_fields,
            bound_parts,
            ty: &expression.ty,
            span: expression.span,
        })
    }

    pub(super) fn std_adt_literal(
        &self,
        constructor: &StdConstructor,
        fields: &[Expression],
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let fields: Vec<&Expression> = fields.iter().collect();
        let values = self.operands(&fields);
        match constructor {
            StdConstructor::OptionNone => js.null(),
            StdConstructor::OptionSome => js.call(self.runtime(RuntimeValue::Some), values),
            StdConstructor::ResultOk => js.call(self.runtime(RuntimeValue::Ok), values),
            StdConstructor::ResultErr => js.call(self.runtime(RuntimeValue::Err), values),
            StdConstructor::OrderingLess
            | StdConstructor::OrderingEqual
            | StdConstructor::OrderingGreater => {
                let member = match constructor {
                    StdConstructor::OrderingLess => OrderingMember::Less,
                    StdConstructor::OrderingEqual => OrderingMember::Equal,
                    StdConstructor::OrderingGreater => OrderingMember::Greater,
                    StdConstructor::OptionNone
                    | StdConstructor::OptionSome
                    | StdConstructor::ResultOk
                    | StdConstructor::ResultErr
                    | StdConstructor::AssertEq
                    | StdConstructor::AssertNe
                    | StdConstructor::AssertMatch
                    | StdConstructor::Reverse
                    | StdConstructor::AssertUnwindSafe
                    | StdConstructor::Wrapping
                    | StdConstructor::Saturating
                    | StdConstructor::RangeFull
                    | StdConstructor::PhantomData
                    | StdConstructor::FmtError
                    | StdConstructor::Tagged(_)
                    | StdConstructor::Alignment(_)
                    | StdConstructor::EntryOccupied(_)
                    | StdConstructor::EntryVacant(_)
                    | StdConstructor::AtomicOrdering(_)
                    | StdConstructor::IoErrorKind(_) => {
                        return self
                            .rejected(span, "rydshift: non-Ordering constructor used as Ordering");
                    }
                };
                self.runtime_member(RuntimeValue::Ordering, member.as_str())
            }
            StdConstructor::AtomicOrdering(ordering) => self.runtime_member(
                RuntimeValue::AtomicOrdering,
                AtomicOrderingMember::of(*ordering).as_str(),
            ),
            StdConstructor::IoErrorKind(kind) => js.string(kind.name()),
            StdConstructor::Alignment(align) => js.string(AlignmentName::of(*align).as_str()),
            StdConstructor::AssertEq => js.string(AssertKind::Eq.as_str()),
            StdConstructor::AssertNe => js.string(AssertKind::Ne.as_str()),
            StdConstructor::AssertMatch => js.string(AssertKind::Match.as_str()),
            StdConstructor::Reverse => self.js.call(
                self.runtime_member(RuntimeValue::Reverse, CollectionMethod::New.as_str()),
                values,
            ),
            StdConstructor::AssertUnwindSafe => self.js.call(
                self.runtime_member(
                    RuntimeValue::AssertUnwindSafe,
                    CollectionMethod::New.as_str(),
                ),
                values,
            ),
            // Each is the integer it holds.
            StdConstructor::Wrapping | StdConstructor::Saturating => {
                match values.into_iter().next() {
                    Some(value) => value,
                    None => self.rejected(
                        span,
                        "rydshift: a wrapper of an integer without the integer it holds",
                    ),
                }
            }
            StdConstructor::RangeFull => self.js.call(
                self.runtime_member(RuntimeValue::RangeFull, RangeMethod::New.as_str()),
                [],
            ),
            StdConstructor::PhantomData => js.undefined(),
            StdConstructor::FmtError => js.call(
                self.runtime_member(RuntimeValue::FmtError, FmtMethod::Error.as_str()),
                [],
            ),
            // A `Cow` of `str` held as an object is the string `into_owned` makes: a borrowed
            // one's has room for exactly its text.
            StdConstructor::Tagged(TaggedVariant::CowBorrowed)
                if matches!(ty, Type::Std(StdType::String, _)) && self.holds_string_objects() =>
            {
                match values.into_iter().next() {
                    Some(text) => js.call(
                        self.runtime_member(RuntimeValue::RustString, StrMethod::From.as_str()),
                        [text],
                    ),
                    None => self.rejected(span, "rydshift: a tagged variant without its value"),
                }
            }
            // A `Cow` of `str` is its text, borrowed or owned alike.
            StdConstructor::Tagged(TaggedVariant::CowBorrowed | TaggedVariant::CowOwned)
                if matches!(ty, Type::Std(StdType::String, _)) =>
            {
                match values.into_iter().next() {
                    Some(text) => text,
                    None => self.rejected(span, "rydshift: a tagged variant without its value"),
                }
            }
            StdConstructor::Tagged(variant) => {
                let tag = (AdtField::Tag.as_str().to_string(), js.string(variant.tag()));
                if !variant.holds() {
                    return js.object([tag]);
                }
                let Some(value) = values.into_iter().next() else {
                    return self.rejected(span, "rydshift: a tagged variant without its value");
                };
                js.object([tag, ("0".to_string(), value)])
            }
            // An entry's variant holds the entry, which is the value of both.
            StdConstructor::EntryOccupied(_) | StdConstructor::EntryVacant(_) => {
                match values.into_iter().next() {
                    Some(entry) => entry,
                    None => self.rejected(span, "rydshift: an entry's variant without its entry"),
                }
            }
        }
    }
}
