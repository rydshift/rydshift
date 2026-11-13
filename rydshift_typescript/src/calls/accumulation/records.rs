//! The records of the standard library's impls of `Sum`, `Product`, `Extend` and
//! `FromIterator`: each steps what it is handed through that one's record.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::super::TsCodegen;
use super::super::super::format::StdCall;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::collection::CollectionMethod;
use super::super::super::runtime::iterator::{IterMethod, IteratorMethod};
use super::super::super::runtime::javascript::AdtField;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;
use super::super::numeric::Numeric;
use super::super::std_trait_items::from_iterator_item;
use super::{MADE, TAKEN, TAKEN_GLUE, TAKEN_RECORD};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a standard impl of `Sum` or `Product`, of a number, an option or a result
    /// of one, or a duration: the runtime's, over the iterator it is handed.
    pub(crate) fn accumulated_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let (function, method) = if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Sum) {
            (IterFunction::Sum, TraitMethod::Sum)
        } else {
            (IterFunction::Product, TraitMethod::Product)
        };
        let item = bound.trait_ref.arguments.first()?;
        let stepped = self.js.call(
            self.runtime_member(
                RuntimeValue::Iter,
                IteratorMethod::from_record(self.program.integers).as_str(),
            ),
            [
                self.js.ident(RecordParameter::Iterator.as_str()),
                self.js.ident(TAKEN_RECORD),
                self.js.ident(TAKEN_GLUE),
            ],
        );
        let accumulated = match self.numeric_consumer(function, &bound.trait_ref.self_ty, span)? {
            Numeric::Operations(method, numeric) => self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                [stepped, numeric],
            ),
            Numeric::Durations(summing) => self.js.call(
                self.runtime_member(RuntimeValue::Duration, summing.as_str()),
                [stepped],
            ),
        };
        let params = vec![
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterator_dictionary(TAKEN, item)),
                optional: false,
            },
            self.taken_glue(),
        ];
        Some(self.js.object([(
            method.as_str().to_string(),
            self.js.typed_arrow_expr(
                &[TAKEN.to_string()],
                params,
                Some(self.compile_type(&bound.trait_ref.self_ty)),
                accumulated,
            ),
        )]))
    }

    /// The record of a standard impl of `Extend`: the iterable made an iterator through its
    /// record, and handed to the collection's `extend` as a call of it would be.
    pub(crate) fn extension_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if let Some(record) = self.path_extension_record(bound, span) {
            return record;
        }
        let extended = &bound.trait_ref.self_ty;
        let element = bound.trait_ref.arguments.first()?;
        let target = RecordParameter::Value.as_str();
        let iterated = self.stepped_iterable()?;
        // Generic code borrows its value mutably as a reference object whatever it is, and an
        // object borrowed mutably is the object, which the reference holds.
        let target_value = if self.reference_is_boxed(extended) {
            self.js.ident(target)
        } else {
            self.js
                .call(self.runtime(RuntimeValue::Deref), [self.js.ident(target)])
        };
        let borrowed = Type::Reference {
            mutable: true,
            pointee: Box::new(extended.clone()),
        };
        let operands = [
            type_operand(borrowed.clone(), span),
            type_operand(Type::Std(StdType::Iterator, vec![element.clone()]), span),
        ];
        let body = self.collect(|| {
            if let Type::Tuple(fields) = extended {
                let records = bound
                    .nested
                    .iter()
                    .filter(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend))
                    .filter_map(|proof| self.trait_record(proof, span))
                    .collect::<Vec<_>>();
                if records.len() != fields.len() {
                    self.error(
                        span,
                        "rydshift: a tuple's `Extend` without each field's impl",
                    );
                    return;
                }
                let extended = self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IterMethod::ExtendTuple.as_str()),
                    [iterated, target_value, self.js.array(records)],
                );
                self.push(self.js.expr_stmt(extended));
                return;
            }
            // `()` takes each item and keeps none, as `for_each(drop)` does.
            if *extended == Type::Unit {
                let visited = self.js.call(
                    self.runtime_member(RuntimeValue::Iter, IterMethod::ForEach.as_str()),
                    [
                        iterated,
                        self.js.arrow_expr(Vec::new(), self.js.undefined()),
                    ],
                );
                self.push(self.js.expr_stmt(visited));
                return;
            }
            let extending = self.std_call_with(
                StdCall {
                    item: StdItem::Vec(VecFunction::Extend),
                    impls: &[],
                    layouts: None,
                    caller: None,
                    site: None,
                },
                &[&operands[0], &operands[1]],
                &Type::Unit,
                span,
                vec![target_value, iterated],
            );
            self.push(self.js.expr_stmt(extending));
        });
        let params = vec![
            JsParam {
                name: target.to_string(),
                ty: Some(self.compile_type(&borrowed)),
                optional: false,
            },
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterable_dictionary(element)),
                optional: false,
            },
            self.taken_glue(),
        ];
        Some(self.js.object([(
            TraitMethod::Extend.as_str().to_string(),
            self.js.generic_arrow(
                &[TAKEN.to_string(), MADE.to_string()],
                params,
                self.compile_type(&Type::Unit),
                body,
            ),
        )]))
    }

    /// The record of a standard impl of `FromIterator`: the iterable made an iterator through
    /// its record, and gathered as `collect` gathers one, with what the impl's proof carries
    /// to build the collection.
    pub(crate) fn collection_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if let Some(record) = self.path_collection_record(bound, span) {
            return record;
        }
        let collected = &bound.trait_ref.self_ty;
        let element = bound.trait_ref.arguments.first()?;
        if let Type::Tuple(fields) = collected {
            return self.tuple_collection_record(bound, fields, element, span);
        }
        let Some(item) = from_iterator_item(collected) else {
            self.error(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
            return None;
        };
        let iterator = type_operand(Type::Std(StdType::Iterator, vec![element.clone()]), span);
        let iterated = self.stepped_iterable()?;
        let body = self.collect(|| {
            let gathered = self.std_call_with(
                StdCall {
                    item,
                    impls: &bound.nested,
                    layouts: bound.layouts,
                    caller: None,
                    site: None,
                },
                &[&iterator],
                gathering_type(collected).as_ref().unwrap_or(collected),
                span,
                vec![iterated],
            );
            self.push(self.js.ret(Some(self.gathered_as(collected, gathered))));
        });
        let params = vec![
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterable_dictionary(element)),
                optional: false,
            },
            self.taken_glue(),
        ];
        Some(self.js.object([(
            TraitMethod::FromIter.as_str().to_string(),
            self.js.generic_arrow(
                &[TAKEN.to_string(), MADE.to_string()],
                params,
                self.compile_type(collected),
                body,
            ),
        )]))
    }

    /// `gathered`, the vector or the string a `FromIterator` into `collected` gathers, as what
    /// `collected` holds it in: a `Cow` owns it, and an `Rc` shares it.
    pub(crate) fn gathered_as(
        &self,
        collected: &Type,
        gathered: JsExpression<'a>,
    ) -> JsExpression<'a> {
        // An option or a result of what wraps it wraps what it holds.
        if let Type::Std(residual @ (StdType::Option | StdType::Result), parts) = collected
            && let Some(held) = parts.first()
            && wraps_gathered(held)
        {
            let name = "gathered";
            let namespace = if *residual == StdType::Option {
                RuntimeValue::Option
            } else {
                RuntimeValue::Result
            };
            return self.js.call(
                self.runtime_member(namespace, "map"),
                [
                    gathered,
                    self.js.arrow_expr(
                        vec![JsParam {
                            name: name.to_string(),
                            ty: None,
                            optional: false,
                        }],
                        self.gathered_as(held, self.js.ident(name)),
                    ),
                ],
            );
        }
        match collected {
            Type::Std(StdType::Cow, _) => self.js.object([
                (
                    AdtField::Tag.as_str().to_string(),
                    self.js.string(TaggedVariant::CowOwned.tag()),
                ),
                ("0".to_string(), gathered),
            ]),
            // Shared or boxed text is the text of the string gathered.
            Type::Std(StdType::Rc, parts) if parts.first() == Some(&Type::Str) => self.js.call(
                self.runtime_member(RuntimeValue::Rc, CollectionMethod::New.as_str()),
                [self.text_of(gathered, &Type::Std(StdType::String, Vec::new()))],
            ),
            Type::Std(StdType::Box, parts) if parts.first() == Some(&Type::Str) => {
                self.text_of(gathered, &Type::Std(StdType::String, Vec::new()))
            }
            Type::Std(StdType::Rc, _) => self.js.call(
                self.runtime_member(RuntimeValue::Rc, CollectionMethod::New.as_str()),
                [gathered],
            ),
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
            | Type::Adt(..)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => gathered,
        }
    }

    /// The record of a tuple's `FromIterator`: each field's default extended by the matching
    /// field of every item tuple.
    fn tuple_collection_record(
        &self,
        bound: &Proof,
        fields: &[Type],
        element: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let defaults: Vec<_> = bound
            .nested
            .iter()
            .filter(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Default))
            .filter_map(|proof| self.trait_record(proof, span))
            .collect();
        let extensions: Vec<_> = bound
            .nested
            .iter()
            .filter(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend))
            .filter_map(|proof| self.trait_record(proof, span))
            .collect();
        if defaults.len() != fields.len() || extensions.len() != fields.len() {
            self.error(
                span,
                "rydshift: a tuple's `FromIterator` without each field's impl",
            );
            return None;
        }
        let initial = self.js.array(defaults.into_iter().map(|record| {
            self.js
                .call(self.js.member(record, TraitMethod::Default.as_str()), [])
        }));
        let iterated = self.stepped_iterable()?;
        let gathered = self.js.call_typed(
            self.runtime_member(RuntimeValue::Iter, IterMethod::CollectTuple.as_str()),
            vec![self.compile_type(&bound.trait_ref.self_ty)],
            [iterated, initial, self.js.array(extensions)],
        );
        let body = self.collect(|| self.push(self.js.ret(Some(gathered))));
        let params = vec![
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterable_dictionary(element)),
                optional: false,
            },
            self.taken_glue(),
        ];
        Some(self.js.object([(
            TraitMethod::FromIter.as_str().to_string(),
            self.js.generic_arrow(
                &[TAKEN.to_string(), MADE.to_string()],
                params,
                self.compile_type(&bound.trait_ref.self_ty),
                body,
            ),
        )]))
    }

    /// The iterable a record's method takes, made an iterator through the record it is handed
    /// with it, which steps it as a runtime iterator.
    pub(super) fn stepped_iterable(&self) -> Option<JsExpression<'a>> {
        let made = AssociatedTypeId::Std(StdAssociatedType::IntoIter);
        let taken_record = || self.js.ident(TAKEN_RECORD);
        Some(
            self.js.call(
                self.runtime_member(
                    RuntimeValue::Iter,
                    IteratorMethod::from_record(self.program.integers).as_str(),
                ),
                [
                    self.js.call(
                        self.js
                            .member(taken_record(), TraitMethod::IntoIter.as_str()),
                        [self.js.ident(RecordParameter::Iterator.as_str())],
                    ),
                    self.js.member(
                        taken_record(),
                        &self.associated_bound_member_name(&made, 0)?,
                    ),
                    self.js
                        .member(taken_record(), &self.associated_drop_member_name(&made)?),
                ],
            ),
        )
    }
}

/// An operand that stands for its type alone: the standard library's calls read only the types
/// of what they are handed.
fn type_operand(ty: Type, span: SpanId) -> Expression {
    Expression {
        kind: ExpressionKind::Literal(Literal::Unit),
        ty,
        span,
    }
}

/// Whether what `collected` holds is gathered wrapped: a `Cow` owns it and an `Rc` shares it.
fn wraps_gathered(collected: &Type) -> bool {
    match collected {
        Type::Std(StdType::Cow | StdType::Rc, _) => true,
        Type::Std(StdType::Box, parts) => parts.first() == Some(&Type::Str),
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
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. } => false,
    }
}

/// What a `FromIterator` into `collected` gathers before `gathered_as` holds it, where that is
/// not `collected` itself: text in a `Cow`, a box or an `Rc` is gathered as a `String`.
pub(crate) fn gathering_type(collected: &Type) -> Option<Type> {
    match collected {
        Type::Std(StdType::Cow | StdType::Box | StdType::Rc, parts)
            if parts.first() == Some(&Type::Str) =>
        {
            Some(Type::Std(StdType::String, Vec::new()))
        }
        Type::Std(residual @ (StdType::Option | StdType::Result), parts) => {
            let (held, rest) = parts.split_first()?;
            let gathered = gathering_type(held)?;
            Some(Type::Std(
                *residual,
                std::iter::once(gathered)
                    .chain(rest.iter().cloned())
                    .collect(),
            ))
        }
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
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. } => None,
    }
}
