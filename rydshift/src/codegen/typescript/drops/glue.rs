//! Type drop glue.

use std::collections::HashSet;

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use oxc_span::SPAN;

use super::shapes::{StdDrop, std_drop};
use super::{DropSupport, TsCodegen};
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::index_number;
use crate::codegen::typescript::js::{
    Function as JsFunction, Param as JsParam, TypeParam, Visibility,
};
use crate::codegen::typescript::names::Positional;
use crate::codegen::typescript::place::may_be_nullish;
use crate::codegen::typescript::runtime::RuntimeValue;
use crate::codegen::typescript::runtime::cells::{CellMember, GuardMember, LockMember};
use crate::codegen::typescript::runtime::dynamic::{ClosureMethod, DynDrop, DynField};
use crate::codegen::typescript::runtime::javascript::{AdtField, RcField, ResultField};
use crate::codegen::typescript::runtime::records::RecordParameter;
use crate::codegen::typescript::types::dynamic::{dyn_tail, fat_tail};
use crate::ir::adt::{Adt, AdtKind, Variant};
use crate::ir::generics::GenericParamId;
use crate::ir::std_item::StdType;
use crate::ir::symbol::{SpanId, SymbolId};
use crate::ir::types::{Captures, Type};

/// The namespace whose `drop` gives back what a value of the type holds: the type's own for a
/// guard, a pointer or a future, and `Iter` for everything that is an iterator.
fn release_namespace(std_type: StdType) -> RuntimeValue {
    if std_type == StdType::Ref {
        RuntimeValue::BorrowRef
    } else if std_type == StdType::RefMut {
        RuntimeValue::BorrowRefMut
    } else if std_type == StdType::Weak {
        RuntimeValue::Weak
    } else if std_type == StdType::MutexGuard {
        RuntimeValue::MutexGuard
    } else if std_type == StdType::RwLockReadGuard {
        RuntimeValue::RwLockReadGuard
    } else if std_type == StdType::RwLockWriteGuard {
        RuntimeValue::RwLockWriteGuard
    } else if std_type == StdType::Rc {
        RuntimeValue::Rc
    } else if std_type == StdType::Future {
        RuntimeValue::Future
    } else {
        RuntimeValue::Iter
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn drop_call(
        &self,
        ty: &Type,
        value: JsExpression<'a>,
    ) -> Option<Statement<'a>> {
        if let Type::Std(std_type, arguments) = ty {
            match std_drop(*std_type) {
                // A guard or a weak pointer gives back what it holds itself. One that guards a
                // trait object is the wrapper half of its pair.
                StdDrop::Releases | StdDrop::Splices => {
                    let guard = if fat_tail(ty).is_some() {
                        self.js.member(value, DynField::Data.as_str())
                    } else {
                        value
                    };
                    let release = self
                        .runtime_member(release_namespace(*std_type), GuardMember::Drop.as_str());
                    return Some(self.js.expr_stmt(self.js.call(release, [guard])));
                }
                // An iterator drops the items it still holds, with the glue its source was
                // handed. A future unwinds from where it is suspended.
                StdDrop::Iterator => {
                    if !self.needs_drop(ty) {
                        return None;
                    }
                    let release = self
                        .runtime_member(release_namespace(*std_type), GuardMember::Drop.as_str());
                    return Some(self.js.expr_stmt(self.js.call(release, [value])));
                }
                // A box is the value it holds.
                StdDrop::Boxed => return self.drop_call(arguments.first()?, value),
                StdDrop::Nothing
                | StdDrop::Shared
                | StdDrop::Payload
                | StdDrop::OkOrError
                | StdDrop::Elements
                | StdDrop::Entries
                | StdDrop::Cell
                | StdDrop::RefCell
                | StdDrop::Lock
                | StdDrop::Opaque => {}
            }
        }
        if let Type::TraitObject(_) = ty {
            let run = self.runtime_member(RuntimeValue::Dyn, DynDrop::Run.as_str());
            return Some(self.js.expr_stmt(self.js.call(run, [value])));
        }
        if let Type::Function { .. } = ty {
            if !self.needs_drop(ty) {
                return None;
            }
            let run = self.runtime_member(RuntimeValue::Closure, ClosureMethod::Drop.as_str());
            return Some(self.js.expr_stmt(self.js.call(run, [value])));
        }
        let glue = self.drop_glue(ty)?;
        Some(
            self.js
                .expr_stmt(self.js.call(self.js.ident(&glue), [value])),
        )
    }

    /// A function that drops a value of `ty`, to be called by code that does not know the
    /// type. `None` when the type has no drop glue.
    pub(in crate::codegen::typescript) fn drop_function(
        &self,
        ty: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let value = RecordParameter::Value.as_str();
        let drop = self.drop_statement(ty, self.js.ident(value), span)?;
        Some(self.js.arrow(
            vec![JsParam {
                name: value.to_string(),
                ty: Some(self.compile_type(ty)),
            }],
            Some(self.js.ty_void()),
            vec![drop],
        ))
    }

    fn drop_glue(&self, ty: &Type) -> Option<String> {
        if let Some(name) = self.drop_glue_names.borrow().get(ty) {
            return Some(name.clone());
        }
        if self.drop_support(ty, &mut HashSet::new()) != DropSupport::Plain {
            return None;
        }
        let index = self.next_drop_glue.get();
        self.next_drop_glue.set(index.saturating_add(1));
        let name = Positional::DropGlue.name(index);
        self.drop_glue_names
            .borrow_mut()
            .insert(ty.clone(), name.clone());
        let value = "value";
        let erased = self.erase_dyn.replace(false);
        let body = self.drop_glue_body(ty, value);
        let parameter = self.compile_type(ty);
        self.erase_dyn.set(erased);
        // Glue is declared beside the items, where no type parameter is in scope: it takes
        // the ones its type mentions as its own.
        let mut mentioned = Vec::new();
        type_parameters(ty, &mut mentioned);
        let names: Vec<String> = mentioned
            .iter()
            .map(|parameter| self.generic_parameter(parameter))
            .collect();
        let declaration = self.js.function_decl(
            &name,
            Visibility::Local,
            JsFunction {
                type_params: TypeParam::unconstrained(&names),
                params: vec![JsParam {
                    name: value.to_string(),
                    ty: Some(parameter),
                }],
                return_type: self.js.ty_void(),
                body,
            },
        );
        self.drop_glue_statements.borrow_mut().push(declaration);
        Some(name)
    }

    fn drop_glue_body(&self, ty: &Type, value: &str) -> Vec<Statement<'a>> {
        let js = &self.js;
        let read = || js.ident(value);
        match ty {
            Type::Adt(symbol, arguments) => self.adt_drops(*symbol, arguments, value),
            Type::Tuple(fields) => fields
                .iter()
                .enumerate()
                .filter_map(|(index, field)| {
                    self.drop_call(field, js.index(read(), js.number(index_number(index))))
                })
                .collect(),
            Type::Array { element, .. } | Type::Slice(element) => {
                self.element_drops(element, read())
            }
            Type::Std(std_type, arguments) => {
                let first = arguments.first();
                // A trait object behind runtime wrappers: the wrappers are the `data` beside
                // the vtable, and what they hold still points to the trait object.
                let fat = fat_tail(ty).is_some();
                let thin = || {
                    if fat {
                        js.member(read(), DynField::Data.as_str())
                    } else {
                        read()
                    }
                };
                let held = |inner: &Type, value: JsExpression<'a>| {
                    if fat && dyn_tail(inner).is_some() {
                        js.object([
                            (DynField::Data.as_str().to_string(), value),
                            (
                                DynField::Vtable.as_str().to_string(),
                                js.member(read(), DynField::Vtable.as_str()),
                            ),
                        ])
                    } else {
                        value
                    }
                };
                match std_drop(*std_type) {
                    StdDrop::Shared => {
                        // `drop()` reports whether this released the last strong reference.
                        let released = js.call(
                            self.runtime_member(RuntimeValue::Rc, GuardMember::Drop.as_str()),
                            [thin()],
                        );
                        let inner = first.and_then(|inner| {
                            let value = js.member(thin(), RcField::Value.as_str());
                            self.drop_call(inner, held(inner, value))
                        });
                        vec![match inner {
                            Some(inner) => js.if_stmt(released, vec![inner], None),
                            None => js.expr_stmt(released),
                        }]
                    }
                    StdDrop::Payload => first
                        .and_then(|payload| {
                            let held = if may_be_nullish(payload) {
                                JsExpression::new_ts_as_expression(
                                    SPAN,
                                    js.call(self.runtime(RuntimeValue::UnwrapSome), [read()]),
                                    self.compile_type(payload),
                                    js,
                                )
                            } else {
                                read()
                            };
                            let inner = self.drop_call(payload, held)?;
                            let present =
                                js.binary(read(), BinaryOperator::StrictInequality, js.null());
                            Some(js.if_stmt(present, vec![inner], None))
                        })
                        .into_iter()
                        .collect(),
                    StdDrop::OkOrError => {
                        let part = |index: usize, field: ResultField| -> Vec<Statement<'a>> {
                            arguments
                                .get(index)
                                .and_then(|part| {
                                    self.drop_call(part, js.member(read(), field.as_str()))
                                })
                                .into_iter()
                                .collect()
                        };
                        let ok = part(0, ResultField::Value);
                        let error = part(1, ResultField::Error);
                        vec![js.if_stmt(
                            js.member(read(), ResultField::Ok.as_str()),
                            ok,
                            Some(error),
                        )]
                    }
                    StdDrop::Elements => first
                        .map(|element| self.element_drops(element, read()))
                        .unwrap_or_default(),
                    StdDrop::Entries => {
                        let entry = "entry";
                        let drops: Vec<Statement<'a>> = arguments
                            .iter()
                            .take(2)
                            .enumerate()
                            .filter_map(|(index, part)| {
                                let held =
                                    js.index(js.ident(entry), js.number(index_number(index)));
                                self.drop_call(part, held)
                            })
                            .collect();
                        if drops.is_empty() {
                            Vec::new()
                        } else {
                            vec![js.for_of(entry, read(), drops)]
                        }
                    }
                    StdDrop::Cell | StdDrop::RefCell => first
                        .and_then(|inner| {
                            let (namespace, method) = if std_drop(*std_type) == StdDrop::Cell {
                                (RuntimeValue::Cell, CellMember::IntoInner.as_str())
                            } else {
                                (RuntimeValue::RefCell, CellMember::IntoInner.as_str())
                            };
                            let value = js.call(self.runtime_member(namespace, method), [thin()]);
                            self.drop_call(inner, held(inner, value))
                        })
                        .into_iter()
                        .collect(),
                    StdDrop::Lock => first
                        .and_then(|inner| {
                            let value =
                                js.call(js.member(thin(), LockMember::ReadValue.as_str()), []);
                            self.drop_call(inner, held(inner, value))
                        })
                        .into_iter()
                        .collect(),
                    StdDrop::Nothing
                    | StdDrop::Releases
                    | StdDrop::Boxed
                    | StdDrop::Iterator
                    | StdDrop::Splices
                    | StdDrop::Opaque => Vec::new(),
                }
            }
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
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => Vec::new(),
        }
    }

    /// `for (const element of value) drop(element)`, or nothing when an element has no glue.
    fn element_drops(&self, element_ty: &Type, value: JsExpression<'a>) -> Vec<Statement<'a>> {
        let element = "element";
        match self.drop_call(element_ty, self.js.ident(element)) {
            Some(inner) => vec![self.js.for_of(element, value, vec![inner])],
            None => Vec::new(),
        }
    }

    fn adt_drops(&self, symbol: SymbolId, arguments: &[Type], value: &str) -> Vec<Statement<'a>> {
        let Some(adt) = self.index.adt(symbol) else {
            return Vec::new();
        };
        let mut body = Vec::new();
        if let Some(destructor) = adt.destructor {
            let span = self
                .krate
                .symbols
                .get(destructor)
                .map_or(SpanId(0), |symbol| symbol.span);
            let call = self
                .js
                .call(self.symbol(destructor, span), [self.js.ident(value)]);
            body.push(self.js.expr_stmt(call));
        }
        match adt.kind {
            AdtKind::Struct => {
                if let Some(variant) = adt.variants.first() {
                    body.extend(self.variant_field_drops(adt, arguments, variant, 0, value));
                }
            }
            AdtKind::Enum => {
                for (variant_index, variant) in adt.variants.iter().enumerate() {
                    let fields =
                        self.variant_field_drops(adt, arguments, variant, variant_index, value);
                    if !fields.is_empty() {
                        let tag = self.js.member(self.js.ident(value), AdtField::Tag.as_str());
                        let test = self.js.binary(
                            tag,
                            BinaryOperator::StrictEquality,
                            self.js.string(&variant.name),
                        );
                        body.push(self.js.if_stmt(test, fields, None));
                    }
                }
            }
        }
        body
    }

    fn variant_field_drops(
        &self,
        adt: &Adt,
        arguments: &[Type],
        variant: &Variant,
        variant_index: usize,
        value: &str,
    ) -> Vec<Statement<'a>> {
        variant
            .fields
            .iter()
            .enumerate()
            .filter_map(|(field_index, field)| {
                let ty = self.adt_field_type(adt, arguments, &field.ty);
                let key = self
                    .naming
                    .fields
                    .get(&(adt.symbol, variant_index, field_index))?;
                self.drop_call(&ty, self.js.member(self.js.ident(value), key))
            })
            .collect()
    }
}

/// The type parameters `ty` mentions, in the order it mentions them.
fn type_parameters(ty: &Type, found: &mut Vec<GenericParamId>) {
    match ty {
        Type::Parameter(parameter) => {
            if !found.contains(parameter) {
                found.push(parameter.clone());
            }
        }
        Type::Reference { pointee, .. } => type_parameters(pointee, found),
        Type::Slice(element) | Type::Array { element, .. } => type_parameters(element, found),
        Type::Tuple(parts) | Type::Adt(_, parts) | Type::Std(_, parts) => {
            for part in parts {
                type_parameters(part, found);
            }
        }
        Type::Function {
            params,
            output,
            captures,
        } => {
            for param in params {
                type_parameters(param, found);
            }
            type_parameters(output, found);
            if let Captures::Owned(owned) = captures {
                for owned in owned {
                    type_parameters(owned, found);
                }
            }
        }
        Type::TraitObject(object) => {
            for (_, associated) in &object.associated {
                type_parameters(associated, found);
            }
        }
        Type::Projection { trait_ref, .. } => {
            type_parameters(&trait_ref.self_ty, found);
            for argument in &trait_ref.arguments {
                type_parameters(argument, found);
            }
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Host(_) => {}
    }
}
