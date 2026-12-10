//! Type drop glue.

mod adts;
mod constraints;
mod mentions;
mod standard;

use rustc_hash::FxHashSet;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::expression::StdField;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use super::shapes::{StdDrop, std_drop};
use super::{DropSupport, TsCodegen};
use crate::index_number;
use crate::js::{Function as JsFunction, Param as JsParam, Visibility};
use crate::names::Positional;
use crate::runtime::RuntimeValue;
use crate::runtime::cells::GuardMember;
use crate::runtime::dynamic::{ClosureMethod, DynDrop, DynField};
use crate::runtime::javascript::std_field_member;
use crate::runtime::records::RecordParameter;
use crate::runtime::vec::VecMethod;
use mentions::{glue_function_drops, opaque_types};

/// The namespace whose `drop` gives back what a value of the type holds: the type's own for a
/// guard, a pointer or a future, and `Iter` for everything that is an iterator.
/// The runtime's drop of an `io::Error`, in `RuntimeValue::Io`.
const IO_DROP_ERROR: &str = "dropError";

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
    } else if std_type == StdType::PeekMut {
        RuntimeValue::PeekMut
    } else if std_type == StdType::Future {
        RuntimeValue::Future
    } else {
        RuntimeValue::Iter
    }
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn drop_call(&self, ty: &Type, value: JsExpression<'a>) -> Option<Statement<'a>> {
        if matches!(ty, Type::Parameter(_) | Type::Projection { .. }) {
            let known = self.fixed_projection(ty);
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
                // The error an `io::Error` was made of drops by its vtable's glue.
                StdDrop::Erased => {
                    let drop = self.runtime_member(RuntimeValue::Io, IO_DROP_ERROR);
                    return Some(self.js.expr_stmt(self.js.call(drop, [value])));
                }
                // A box is the value it holds.
                StdDrop::Boxed => return self.drop_call(arguments.first()?, value),
                StdDrop::Field => {
                    return self.drop_call(
                        arguments.first()?,
                        self.js
                            .member(value, std_field_member(StdField::ReverseValue)?),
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
                | StdDrop::Once
                | StdDrop::Lazy
                | StdDrop::Members(_)
                | StdDrop::Flushes(_)
                | StdDrop::Lock
                | StdDrop::Poisoned
                | StdDrop::TryLocked
                | StdDrop::Ends
                | StdDrop::VacantKey
                | StdDrop::Closes => {}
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
        let mut arguments = vec![value];
        if let Type::Adt(symbol, _, const_arguments) = ty {
            let span = self.symbol_span(*symbol)?;
            arguments.extend(
                const_arguments
                    .iter()
                    .map(|argument| self.const_argument(argument, span)),
            );
        }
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
                |opaque| match self.drop_support(opaque, &mut FxHashSet::default()) {
                    DropSupport::Plain => self.glue_function(opaque),
                    DropSupport::None => None,
                },
            )
            .collect();
        self.trailing_optional(glue)
    }

    /// A function that drops a value of `ty`, to be called by code that does not know the
    /// type. `None` when the type has no drop glue.
    pub(crate) fn drop_function(&self, ty: &Type) -> Option<JsExpression<'a>> {
        match self.drop_support(ty, &mut FxHashSet::default()) {
            DropSupport::None => None,
            DropSupport::Plain => self.glue_function(ty),
        }
    }

    /// The function that drops a value of `ty`, whose glue is generated.
    fn glue_function(&self, ty: &Type) -> Option<JsExpression<'a>> {
        if matches!(ty, Type::Parameter(_) | Type::Projection { .. }) {
            let known = self.fixed_projection(ty);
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
                ty: Some(self.generic_argument_type(ty)),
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
        if self.drop_support(ty, &mut FxHashSet::default()) != DropSupport::Plain {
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
            .map(|(index, opaque)| {
                (
                    self.projection_key(opaque),
                    Positional::Associated.name(index),
                )
            })
            .collect();
        let outer_glue = self
            .parameter_glue
            .replace(handed.iter().cloned().collect());
        let outer_names = self
            .projection_names
            .replace(associated.iter().cloned().collect());
        let outer_applied = self.applied_names.replace(
            opaque
                .iter()
                .filter(|opaque| matches!(opaque, Type::Projection { .. }))
                .cloned()
                .zip(associated.iter().map(|(_, name)| name.clone()))
                .collect(),
        );
        let outer_known = self.projections.take();
        let erased = self.erase_dyn.replace(false);
        let body = self.drop_glue_body(ty, value);
        let mut params = vec![JsParam {
            name: value.to_string(),
            ty: Some(self.generic_argument_type(ty)),
            optional: false,
        }];
        if let Type::Adt(symbol, _, const_arguments) = ty {
            params.extend(const_arguments.iter().enumerate().map(|(index, argument)| {
                JsParam {
                    name: self.drop_const_name(argument, index),
                    ty: self
                        .drop_const_type(*symbol, index)
                        .map(|ty| self.compile_type(ty)),
                    optional: false,
                }
            }));
        }
        params.extend(
            handed
                .into_iter()
                .map(|(opaque, name)| self.glue_parameter(name, &opaque)),
        );
        self.erase_dyn.set(erased);
        self.projections.replace(outer_known);
        self.projection_names.replace(outer_names);
        self.applied_names.replace(outer_applied);
        self.parameter_glue.replace(outer_glue);
        let type_params = self.glue_type_params(
            ty,
            &mentioned,
            associated.into_iter().map(|(_, name)| name).collect(),
        );
        let declaration = self.js.function_decl(
            &name,
            Visibility::Local,
            JsFunction {
                type_params,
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
            Type::Adt(symbol, arguments, const_arguments) => self.adt_drops(
                *symbol,
                (arguments, const_arguments),
                &const_arguments
                    .iter()
                    .enumerate()
                    .map(|(index, argument)| self.drop_const_name(argument, index))
                    .collect::<Vec<_>>(),
                value,
            ),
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
            | Type::RawPointer { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => Vec::new(),
        }
    }

    /// The parameter of generated drop glue that carries one const argument.
    fn drop_const_name(&self, argument: &ConstArgument, index: usize) -> String {
        match argument {
            ConstArgument::Parameter(parameter) => self.const_parameter(parameter),
            ConstArgument::Value { .. } | ConstArgument::Built { .. } => {
                format!("const{index}")
            }
        }
    }

    /// The declared type of the const argument at `index` on `symbol`.
    fn drop_const_type(&self, symbol: SymbolId, index: usize) -> Option<&Type> {
        self.index
            .adt(symbol)?
            .generics
            .params
            .iter()
            .filter_map(|parameter| match &parameter.kind {
                GenericParamKind::Const(ty) => Some(ty),
                GenericParamKind::Type => None,
            })
            .nth(index)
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
    pub(crate) fn each_dropped(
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
