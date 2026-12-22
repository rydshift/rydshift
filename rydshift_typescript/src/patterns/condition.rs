//! Pattern tests and bindings against Rust places.

use std::collections::BTreeMap;

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, LogicalOperator};
use rydshift_ir::adt::AdtKind;
use rydshift_ir::pattern::{BindingRead, Pattern, SliceKind, SliceRest, SliceRestView};
use rydshift_ir::symbol::{LocalId, SymbolId};
use rydshift_ir::types::{Ty, Type};

use super::super::TsCodegen;
use super::super::expressions::program_callables::references::FieldPlace;
use super::super::place::{PatternIndex, PatternPlace};
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::{AdtField, ArrayMember};
use super::super::runtime::vec::VecMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn pattern_condition(
        &self,
        pattern: &Pattern,
        value: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let name = self.temp("patternValue");
        self.push(self.js.let_decl(&name, None, Some(value), true));
        self.pattern_place_condition(pattern, &PatternPlace::Local(name))
    }

    pub(crate) fn pattern_place_condition(
        &self,
        pattern: &Pattern,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match pattern {
            Pattern::Wildcard => js.bool(true),
            Pattern::Never => js.bool(false),
            Pattern::Binding { local, read } => self.bind_pattern_place(*local, read, place),
            Pattern::BindingAt {
                local,
                read,
                pattern,
            } => self.conjunction([
                self.bind_pattern_place(*local, read, place),
                self.pattern_place_condition(pattern, place),
            ]),
            Pattern::Deref {
                pattern,
                mutability,
                pointee,
            } => {
                let placed = self.place_behind(pattern, pointee, place);
                let inner = place.clone().dereference(*mutability, pointee, self);
                let condition = self.pattern_place_condition(pattern, &inner);
                self.conjunction(placed.into_iter().chain([condition]))
            }
            Pattern::DerefCall {
                operand,
                call,
                mutability,
                target,
                pattern,
            } => self.deref_call_condition(*operand, call, *mutability, target, pattern, place),
            Pattern::Literal { value, ty, span } => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                self.literal(value, ty, *span),
            ),
            Pattern::Range {
                low,
                high,
                inclusive,
                ty,
                span,
            } => {
                let mut conditions = Vec::new();
                if let Some(low) = low {
                    let low = self.literal(low, ty, *span);
                    conditions.push(js.binary(
                        self.comparable_pattern_value(low, ty),
                        BinaryOperator::LessEqualThan,
                        self.comparable_pattern_value(place.read(self), ty),
                    ));
                }
                if let Some(high) = high {
                    let high = self.literal(high, ty, *span);
                    conditions.push(js.binary(
                        self.comparable_pattern_value(place.read(self), ty),
                        if *inclusive {
                            BinaryOperator::LessEqualThan
                        } else {
                            BinaryOperator::LessThan
                        },
                        self.comparable_pattern_value(high, ty),
                    ));
                }
                self.conjunction(conditions)
            }
            Pattern::Or {
                id,
                alternatives: patterns,
            } => {
                // Where an alternative moves a part the others do not, which one matched is
                // kept, for the code it guards to say which parts moved.
                let matched = self.matched_alternative(*id);
                // The outermost or-pattern's alternatives share where what they bind lies.
                let outermost = self.shared_places.borrow().is_none();
                if outermost {
                    self.shared_places.replace(Some(BTreeMap::new()));
                }
                let condition =
                    patterns
                        .iter()
                        .enumerate()
                        .fold(js.bool(false), |left, (index, pattern)| {
                            let condition = self.pattern_place_condition(pattern, place);
                            let right = match &matched {
                                Some(matched) => js.logical(
                                    condition,
                                    LogicalOperator::And,
                                    js.sequence([
                                        js.assign(
                                            js.target_ident(matched),
                                            js.number(super::super::index_number(index)),
                                        ),
                                        js.bool(true),
                                    ]),
                                ),
                                None => condition,
                            };
                            js.logical(left, LogicalOperator::Or, right)
                        });
                if outermost {
                    self.shared_places.replace(None);
                }
                condition
            }
            Pattern::Tuple(fields) => self.field_conditions(fields, place, |index, place| {
                place.index(PatternIndex::Number(index))
            }),
            Pattern::Slice {
                kind,
                prefix,
                rest,
                suffix,
            } => self.slice_conditions(*kind, prefix, rest.as_ref(), suffix, place),
            Pattern::Adt {
                symbol,
                variant,
                fields,
                ty,
            } => self.adt_conditions(*symbol, *variant, fields, ty, place),
            Pattern::StdAdt {
                constructor,
                fields,
                ty,
            } => self.std_pattern_conditions(*constructor, fields, ty, place),
        }
    }

    fn bind_pattern_place(
        &self,
        local: LocalId,
        read: &BindingRead,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let Some(name) = self.local_name(local) else {
            return self.js.bool(false);
        };
        let Some(declared) = self.body.get().and_then(|body| body.local(local)) else {
            return self.js.bool(false);
        };
        let mut assignments = Vec::new();
        let value = match read {
            // A reference held as the value is bound as a `Ref` of no address, which is followed
            // to where its place is read.
            BindingRead::Move | BindingRead::Copy { .. }
                if matches!(place, PatternPlace::Valued(_))
                    && !self.valued_locals.borrow().contains(&local) =>
            {
                self.taint_addressed(local);
                self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "fixed"),
                    [place.read(self)],
                )
            }
            BindingRead::Move => place.read(self),
            BindingRead::Shared => {
                let read = place.read(self);
                if let Type::Reference { pointee, .. } = &declared.ty {
                    self.bound_reference(read, local, pointee, false)
                } else {
                    read
                }
            }
            BindingRead::Relocated(storage) => {
                self.relocated(place.read(self), storage, declared.span)
            }
            BindingRead::Copy { bound_parts, span } => {
                let mut copied = None;
                let statements = self.collect(|| {
                    copied =
                        Some(self.copy_value(place.read(self), &declared.ty, bound_parts, *span));
                });
                let Some(copied) = copied else {
                    return self.rejected(*span, "rydshift: copied pattern binding is missing");
                };
                if statements.is_empty() {
                    copied
                } else {
                    // The copy is made in a closure, of what the place holds as it is now.
                    let held = self.temp("held");
                    self.push(self.js.let_decl(
                        &held,
                        Some(self.compile_type(&declared.ty)),
                        None,
                        false,
                    ));
                    assignments.push(
                        self.js
                            .assign(self.js.target_ident(&held), place.read(self)),
                    );
                    let mut closure_copy = None;
                    let closure_statements = self.collect(|| {
                        closure_copy = Some(self.copy_value(
                            self.js.ident(&held),
                            &declared.ty,
                            bound_parts,
                            *span,
                        ));
                    });
                    let Some(closure_copy) = closure_copy else {
                        return self.rejected(*span, "rydshift: copied pattern binding is missing");
                    };
                    self.wrap_copy_branch(closure_copy, closure_statements, &declared.ty)
                }
            }
            BindingRead::Mutable => match &declared.ty {
                Type::Reference { pointee, .. } => {
                    self.bound_reference(place.borrow_mut(self, pointee), local, pointee, true)
                }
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
                | Type::Std(_, _) => place.read(self),
            },
        };
        assignments.push(self.js.assign(self.js.target_ident(&name), value));
        if let Some(flag) = self.drop_flags.borrow().get(&local)
            && !self.guarded_bindings.get()
        {
            assignments.push(
                self.js
                    .assign(self.js.target_ident(flag), self.js.bool(true)),
            );
        }
        assignments.push(self.js.bool(true));
        self.js.sequence(assignments)
    }

    fn field_conditions(
        &self,
        fields: &[(usize, Pattern)],
        place: &PatternPlace,
        field_place: impl Fn(usize, PatternPlace) -> PatternPlace,
    ) -> JsExpression<'a> {
        self.conjunction(fields.iter().map(|(index, pattern)| {
            let field = field_place(*index, place.clone());
            self.pattern_place_condition(pattern, &field)
        }))
    }

    fn slice_conditions(
        &self,
        kind: SliceKind,
        prefix: &[Pattern],
        rest: Option<&SliceRest>,
        suffix: &[Pattern],
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let fixed = prefix.len().saturating_add(suffix.len());
        let mut conditions = vec![
            self.js.binary(
                self.js
                    .member(place.read(self), ArrayMember::Length.as_str()),
                if rest.is_some() {
                    BinaryOperator::GreaterEqualThan
                } else {
                    BinaryOperator::StrictEquality
                },
                self.js.number(super::super::index_number(fixed)),
            ),
        ];
        conditions.extend(prefix.iter().enumerate().map(|(index, pattern)| {
            let element = place.clone().index(PatternIndex::SliceNumber(index));
            self.pattern_place_condition(pattern, &element)
        }));
        conditions.extend(suffix.iter().enumerate().map(|(index, pattern)| {
            let element = place
                .clone()
                .index(PatternIndex::FromEnd(suffix.len().saturating_sub(index)));
            self.pattern_place_condition(pattern, &element)
        }));
        if let Some(rest) = rest
            && !matches!(rest.pattern.as_ref(), Pattern::Wildcard)
        {
            let (SliceRestView::Shared(ty) | SliceRestView::Mutable(ty)) = &rest.view;
            let name = self.temp("rest");
            // One the crate reads the elements of is a view of them, as a reference to it is.
            let held = Type::Reference {
                mutable: false,
                pointee: Ty::new(ty.peel_references().clone()),
            };
            let viewed = matches!(rest.view, SliceRestView::Shared(_))
                && self.addressed.own().holds(ty.peel_references());
            let written = self.compile_type(if viewed { &held } else { ty });
            self.push(self.js.let_decl(&name, Some(written), None, false));
            let value = self.slice_rest_value(kind, place, &rest.view, prefix.len(), suffix.len());
            conditions.push(self.js.sequence([
                self.js.assign(self.js.target_ident(&name), value),
                self.js.bool(true),
            ]));
            conditions
                .push(self.pattern_place_condition(&rest.pattern, &PatternPlace::Local(name)));
        }
        self.conjunction(conditions)
    }

    fn adt_conditions(
        &self,
        symbol: SymbolId,
        variant: usize,
        fields: &[(usize, Pattern)],
        ty: &Type,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let Some(definition) = self
            .index
            .adt(symbol)
            .and_then(|adt| self.built_fields(adt))
        else {
            return self.js.bool(false);
        };
        let Some(named_variant) = definition.variants.get(variant) else {
            return self.js.bool(false);
        };
        let unit_enum = definition.kind == AdtKind::Enum
            && definition
                .variants
                .iter()
                .all(|candidate| candidate.fields.is_empty());
        if unit_enum {
            return self.js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                self.js.string(&named_variant.name),
            );
        }
        let mut conditions = Vec::new();
        let held = if definition.kind == AdtKind::Enum {
            Some(self.held_variant(place, ty, fields, &mut conditions))
        } else {
            None
        };
        let place = held.as_ref().unwrap_or(place);
        if definition.kind == AdtKind::Enum {
            conditions.push(self.js.binary(
                self.js.member(place.read(self), AdtField::Tag.as_str()),
                BinaryOperator::StrictEquality,
                self.js.string(&named_variant.name),
            ));
        }
        for (field, pattern) in fields {
            if let Some(key) = self.naming.fields.get(&(symbol, variant, *field)) {
                let field_place = FieldPlace {
                    symbol,
                    variant,
                    field: *field,
                };
                let held = place.clone().field(key);
                let declared_at = self.krate.symbols.get(symbol).map(|symbol| symbol.span);
                let field_place = match (self.matched_field_type(ty, field_place), declared_at) {
                    (Some(actual), Some(span)) => held.given(self, field_place, &actual, span),
                    (Some(_) | None, _) => held,
                };
                conditions.push(self.pattern_place_condition(pattern, &field_place));
            }
        }
        self.conjunction(conditions)
    }

    fn slice_rest_value(
        &self,
        kind: SliceKind,
        place: &PatternPlace,
        view: &SliceRestView,
        prefix: usize,
        suffix: usize,
    ) -> JsExpression<'a> {
        let end = self.js.binary(
            self.js
                .member(place.read(self), ArrayMember::Length.as_str()),
            BinaryOperator::Subtraction,
            self.js.number(super::super::index_number(suffix)),
        );
        let method = match (kind, view) {
            (SliceKind::Array { .. } | SliceKind::Slice, SliceRestView::Shared(rest)) => {
                if self.addressed.own().holds(rest.peel_references()) {
                    VecMethod::SliceMut
                } else {
                    VecMethod::Slice
                }
            }
            // An array is an array wherever generated code reads one, so the rest of one that
            // borrows its elements mutably is an array over them.
            (SliceKind::Array { .. }, SliceRestView::Mutable(_)) => VecMethod::ArrayViewMut,
            (SliceKind::Slice, SliceRestView::Mutable(_)) => VecMethod::SliceMut,
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            [
                place.read(self),
                self.js.number(super::super::index_number(prefix)),
                end,
            ],
        )
    }
}
