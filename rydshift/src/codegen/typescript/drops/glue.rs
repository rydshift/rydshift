//! Type drop glue.

mod adts;
mod mentions;
mod standard;

use std::collections::HashSet;

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::shapes::{StdDrop, std_drop};
use super::{DropSupport, TsCodegen};
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::index_number;
use crate::codegen::typescript::js::{
    Function as JsFunction, Param as JsParam, TypeParam, Visibility,
};
use crate::codegen::typescript::names::Positional;
use crate::codegen::typescript::runtime::RuntimeValue;
use crate::codegen::typescript::runtime::cells::GuardMember;
use crate::codegen::typescript::runtime::dynamic::{ClosureMethod, DynDrop, DynField};
use crate::codegen::typescript::runtime::javascript::std_field_member;
use crate::codegen::typescript::runtime::records::RecordParameter;
use crate::codegen::typescript::runtime::vec::VecMethod;
use crate::ir::expression::StdField;
use crate::ir::std_item::StdType;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;
use mentions::{glue_function_drops, opaque_types};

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
        if matches!(ty, Type::Parameter(_) | Type::Projection { .. }) {
            let known = self.projections.borrow().get(ty).cloned();
            return match known {
                Some(known) => self.drop_call(&known, value),
                None => self.held_drop(ty, value),
            };
        }
        if let Type::Std(std_type, arguments) = ty {
            match std_drop(*std_type) {
                // A guard or a weak pointer gives back what it holds itself. One that guards a
                // trait object is the wrapper half of its pair.
                StdDrop::Releases | StdDrop::Splices => {
                    let guard = if self.fat_tail(ty).is_some() {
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
                StdDrop::Field => {
                    return self.drop_call(
                        arguments.first()?,
                        self.js
                            .member(value, std_field_member(StdField::ReverseValue)),
                    );
                }
                StdDrop::Nothing
                | StdDrop::Shared
                | StdDrop::Payload
                | StdDrop::OkOrError
                | StdDrop::Tagged
                | StdDrop::Elements
                | StdDrop::Entries
                | StdDrop::Table
                | StdDrop::Cell
                | StdDrop::RefCell
                | StdDrop::Lock
                | StdDrop::Opaque
                | StdDrop::Ends
                | StdDrop::VacantKey => {}
            }
        }
        if let Type::TraitObject(object) = ty {
            // An object of an iterator trait is an iterator of the runtime's, which drops what
            // it owns itself.
            if object.iterator_item().is_some() {
                let release = self.runtime_member(RuntimeValue::Iter, GuardMember::Drop.as_str());
                return Some(self.js.expr_stmt(self.js.call(release, [value])));
            }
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
        let mut arguments = vec![value];
        arguments.extend(self.mentioned_glue(ty));
        Some(
            self.js
                .expr_stmt(self.js.call(self.js.ident(&glue), arguments)),
        )
    }

    /// What the glue function of `ty` is handed for the type parameters and associated types
    /// that `ty` mentions: the glue each has here. Only a type whose glue is generated has its
    /// glue function called, so a mentioned type whose glue is not generated is one it does not
    /// drop, and is handed none.
    fn mentioned_glue(&self, ty: &Type) -> Vec<JsExpression<'a>> {
        let glue = opaque_types(ty)
            .iter()
            .map(
                |opaque| match self.drop_support(opaque, &mut HashSet::new()) {
                    DropSupport::Plain => self.glue_function(opaque),
                    DropSupport::None | DropSupport::Unsupported => None,
                },
            )
            .collect();
        self.trailing_optional(glue)
    }

    /// A function that drops a value of `ty`, to be called by code that does not know the
    /// type. `None` when the type has no drop glue, and when its glue is not generated, which
    /// is reported at `span`.
    pub(in crate::codegen::typescript) fn drop_function(
        &self,
        ty: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        match self.drop_support(ty, &mut HashSet::new()) {
            DropSupport::None => None,
            DropSupport::Plain => self.glue_function(ty),
            DropSupport::Unsupported => {
                self.reject_unsupported_drop(ty, span);
                None
            }
        }
    }

    /// The function that drops a value of `ty`, whose glue is generated.
    fn glue_function(&self, ty: &Type) -> Option<JsExpression<'a>> {
        if matches!(ty, Type::Parameter(_) | Type::Projection { .. }) {
            let known = self.projections.borrow().get(ty).cloned();
            return match known {
                Some(known) => self.glue_function(&known),
                None => self.held_glue(ty),
            };
        }
        if glue_function_drops(ty)
            && self.mentioned_glue(ty).is_empty()
            && let Some(glue) = self.drop_glue(ty)
        {
            return Some(self.js.ident(&glue));
        }
        let value = RecordParameter::Value.as_str();
        let drop = self.drop_call(ty, self.js.ident(value))?;
        Some(self.js.arrow(
            vec![JsParam {
                name: value.to_string(),
                ty: Some(self.compile_type(ty)),
                optional: false,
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
        // Glue is declared beside the items, where no type parameter is in scope and no bound
        // has a record: it takes the parameters its type mentions as its own, stands each
        // associated type for one more, and takes the glue of each of them.
        let mut mentioned = Vec::new();
        ty.collect_parameters(&mut mentioned);
        let opaque = opaque_types(ty);
        let handed: Vec<(Type, String)> = opaque
            .iter()
            .enumerate()
            .map(|(index, opaque)| (opaque.clone(), Positional::Drop.name(index)))
            .collect();
        let associated: Vec<(Type, String)> = opaque
            .iter()
            .filter(|opaque| matches!(opaque, Type::Projection { .. }))
            .enumerate()
            .map(|(index, opaque)| (opaque.clone(), Positional::Associated.name(index)))
            .collect();
        let outer_glue = self
            .parameter_glue
            .replace(handed.iter().cloned().collect());
        let outer_names = self
            .projection_names
            .replace(associated.iter().cloned().collect());
        let outer_known = self.projections.take();
        let erased = self.erase_dyn.replace(false);
        let body = self.drop_glue_body(ty, value);
        let mut params = vec![JsParam {
            name: value.to_string(),
            ty: Some(self.compile_type(ty)),
            optional: false,
        }];
        params.extend(
            handed
                .into_iter()
                .map(|(opaque, name)| self.glue_parameter(name, &opaque)),
        );
        self.erase_dyn.set(erased);
        self.projections.replace(outer_known);
        self.projection_names.replace(outer_names);
        self.parameter_glue.replace(outer_glue);
        let names: Vec<String> = mentioned
            .iter()
            .map(|parameter| self.generic_parameter(parameter))
            .chain(associated.into_iter().map(|(_, name)| name))
            .collect();
        let declaration = self.js.function_decl(
            &name,
            Visibility::Local,
            JsFunction {
                type_params: TypeParam::unconstrained(&names),
                params,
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
            Type::Tuple(fields) => self.continuing(
                fields
                    .iter()
                    .enumerate()
                    .filter_map(|(index, field)| {
                        self.drop_call(field, js.index(read(), js.number(index_number(index))))
                    })
                    .collect(),
            ),
            Type::Array { element, .. } | Type::Slice(element) => {
                self.element_drops(element, read())
            }
            Type::Std(std_type, arguments) => self.std_drops(ty, *std_type, arguments, value),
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
            Some(inner) => vec![self.each_dropped(value, element, vec![inner])],
            None => Vec::new(),
        }
    }

    /// `body` run for each of `values`, bound to `binding`, by the runtime's `dropEach`, which
    /// goes on to the rest when one panics.
    pub(in crate::codegen::typescript) fn each_dropped(
        &self,
        values: JsExpression<'a>,
        binding: &str,
        body: Vec<Statement<'a>>,
    ) -> Statement<'a> {
        let js = &self.js;
        let drop = js.arrow(
            vec![JsParam {
                name: binding.to_string(),
                ty: None,
                optional: false,
            }],
            None,
            body,
        );
        js.expr_stmt(js.call(
            self.runtime_member(RuntimeValue::Vec, VecMethod::DropEach.as_str()),
            [values, drop],
        ))
    }
}
