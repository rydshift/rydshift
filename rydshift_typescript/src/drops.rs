//! Scoped drops and live flags.

mod binders;
mod glue;
mod loops;
mod owned;
mod parameters;
pub(super) use parameters::carries_associated_glue;
mod parts;
mod shapes;
pub(super) mod temporaries;
mod unwinding;

use std::collections::HashSet;

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use rydshift_ir::adt::{Adt, Representation};
use rydshift_ir::body::{LocalInitialization, Statement as IrStatement, UnsupportedMoveKind};
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::host::HostType;
use rydshift_ir::host::web::{WebClass, WebType};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{ArrayLength, Captures, Type};

use super::TsCodegen;
use super::items::substitutions::substitute_parameters;
use super::runtime::javascript::AdtField;
use shapes::{StdDrop, std_drop};

#[derive(Clone, Copy, PartialEq, Eq)]
enum DropSupport {
    None,
    Plain,
    /// It has drop glue, and part of it is not generated yet.
    Unsupported,
}

#[derive(Clone, Copy)]
pub(super) enum DropFlagState {
    Live,
    Uninitialized,
}

impl<'a> TsCodegen<'_, 'a> {
    fn drop_support(&self, ty: &Type, visiting: &mut HashSet<Type>) -> DropSupport {
        if !visiting.insert(ty.clone()) {
            return DropSupport::None;
        }
        match ty {
            Type::Adt(symbol, arguments) => {
                let Some(adt) = self.index.adt(*symbol) else {
                    return DropSupport::None;
                };
                let fields = match &adt.representation {
                    Representation::Fields(fields) => fields,
                    // The island drops what it keeps, when generated code may hold any of it.
                    Representation::Opaque(opaque) => {
                        return match opaque.drop {
                            Some(_) => DropSupport::Plain,
                            None => DropSupport::None,
                        };
                    }
                };
                fields
                    .variants
                    .iter()
                    .flat_map(|variant| &variant.fields)
                    .fold(
                        if adt.destructor.is_some() {
                            DropSupport::Plain
                        } else {
                            DropSupport::None
                        },
                        |support, field| {
                            let field_ty = self.adt_field_type(adt, arguments, &field.ty);
                            merge_support(support, self.drop_support(&field_ty, visiting))
                        },
                    )
            }
            Type::Tuple(fields) => self.parts_support(fields, visiting),
            Type::Array { element, .. } | Type::Slice(element) => {
                self.drop_support(element, visiting)
            }
            Type::Std(std_type, arguments) => match std_drop(*std_type) {
                StdDrop::Nothing => DropSupport::None,
                StdDrop::Releases | StdDrop::Splices => DropSupport::Plain,
                // What an iterator or a future owns is listed after the type it yields.
                StdDrop::Iterator => {
                    self.parts_support(Type::owned_by_iterator(*std_type, arguments), visiting)
                }
                StdDrop::Shared => {
                    merge_support(DropSupport::Plain, self.parts_support(arguments, visiting))
                }
                StdDrop::Boxed
                | StdDrop::Field
                | StdDrop::Payload
                | StdDrop::OkOrError
                | StdDrop::Tagged
                | StdDrop::Elements
                | StdDrop::Entries
                | StdDrop::Table
                | StdDrop::Cell
                | StdDrop::RefCell
                | StdDrop::Ends
                | StdDrop::Lock => self.parts_support(arguments, visiting),
                StdDrop::Opaque => self.opaque_support(arguments, visiting),
                StdDrop::VacantKey => {
                    self.parts_support(arguments.get(..1).unwrap_or_default(), visiting)
                }
            },
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            // The platform owns a host value: nothing here drops it.
            | Type::Host(_) => DropSupport::None,
            // Its glue is whatever this item was handed for it: as a parameter, or in the
            // record of the bound that defines an associated type.
            Type::Parameter(_) | Type::Projection { .. } => {
                let known = self.projections.borrow().get(ty).cloned();
                match known {
                    Some(known) => self.drop_support(&known, visiting),
                    None if self.held_glue(ty).is_some() => DropSupport::Plain,
                    None => DropSupport::None,
                }
            }
            // A closure drops what it captured by move. What a `dyn Fn` owns is known only
            // to the closure behind it, which the runtime keeps a drop for.
            Type::Function { captures, .. } => match captures {
                Captures::None => DropSupport::None,
                Captures::Owned(owned) => self.parts_support(owned, visiting),
                Captures::Unknown => DropSupport::Plain,
            },
            // The concrete type is not known here: its glue, if any, is in the vtable.
            Type::TraitObject(_) => DropSupport::Plain,
        }
    }

    /// The support of a value that drops each of `parts`.
    fn parts_support(&self, parts: &[Type], visiting: &mut HashSet<Type>) -> DropSupport {
        parts.iter().fold(DropSupport::None, |support, part| {
            merge_support(support, self.drop_support(part, visiting))
        })
    }

    fn opaque_support(&self, fields: &[Type], visiting: &mut HashSet<Type>) -> DropSupport {
        if fields
            .iter()
            .any(|field| self.drop_support(field, visiting) != DropSupport::None)
        {
            DropSupport::Unsupported
        } else {
            DropSupport::None
        }
    }

    fn adt_field_type(&self, adt: &Adt, arguments: &[Type], field: &Type) -> Type {
        substitute_parameters(field, &|parameter| {
            let position = adt
                .generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .position(|param| param.id == *parameter)?;
            arguments.get(position).cloned()
        })
    }

    pub(super) fn local_drop(&self, local: LocalId) -> Option<Statement<'a>> {
        let declared = self.body.get()?.local(local)?;
        let support = self.drop_support(&declared.ty, &mut HashSet::new());
        if support == DropSupport::None {
            return None;
        }
        match support {
            DropSupport::None => None,
            DropSupport::Plain => {
                let name = self.local_name(local)?;
                // Field by field where a field may have moved out on its own.
                let mut drops = self.part_drops(local, &[], &declared.ty, &name);
                if drops.is_empty() {
                    return None;
                }
                match self.drop_flags.borrow().get(&local) {
                    Some(flag) => Some(self.js.if_stmt(self.js.ident(flag), drops, None)),
                    None if drops.len() == 1 => drops.pop(),
                    None => Some(self.js.block(drops)),
                }
            }
            DropSupport::Unsupported => {
                self.reject_unsupported_drop(&declared.ty, declared.span);
                None
            }
        }
    }

    fn reject_unsupported_drop(&self, ty: &Type, span: SpanId) {
        self.error(
            span,
            format!(
                "rydshift: dropping a value of type `{}` is not generated yet",
                self.drop_type_name(ty)
            ),
        );
    }

    pub(super) fn register_drop_flag(
        &self,
        local: LocalId,
        state: DropFlagState,
    ) -> Option<Statement<'a>> {
        let declared = self.body.get()?.local(local)?;
        if self.drop_support(&declared.ty, &mut HashSet::new()) != DropSupport::Plain {
            return None;
        }
        let needs_flag = !declared.usage.moves.is_empty()
            || declared.usage.initialization == LocalInitialization::Uninitialized;
        if !needs_flag {
            return None;
        }
        let flag = self.temp("live");
        self.drop_flags.borrow_mut().insert(local, flag.clone());
        let value = match state {
            DropFlagState::Live => self.js.bool(true),
            DropFlagState::Uninitialized => self.js.bool(false),
        };
        Some(self.js.let_decl(&flag, None, Some(value), false))
    }

    pub(super) fn clear_drop_flag(&self, local: LocalId, span: SpanId) {
        let moves_here = self
            .body
            .get()
            .is_some_and(|body| body.moves_local_at(local, span));
        if !moves_here {
            return;
        }
        if let Some(flag) = self.drop_flags.borrow().get(&local).cloned() {
            let clear = self
                .js
                .assign(self.js.target_ident(&flag), self.js.bool(false));
            self.push(self.js.expr_stmt(clear));
        }
    }

    pub(super) fn reject_unsupported_move(&self, expression: &Expression) -> bool {
        let unsupported = self
            .body
            .get()
            .and_then(|body| body.unsupported_move_at(expression.span));
        let Some(kind) = unsupported else {
            return false;
        };
        if self.drop_support(&expression.ty, &mut HashSet::new()) == DropSupport::None {
            return false;
        }
        let detail = match kind {
            UnsupportedMoveKind::Partial(_) => "a partial move",
            UnsupportedMoveKind::Place => "a move out of a place",
            UnsupportedMoveKind::Temporary => return self.reject_temporary(expression),
        };
        self.error(
            expression.span,
            format!(
                "rydshift: {detail} of type `{}` is not generated for values with drop glue",
                self.drop_type_name(&expression.ty)
            ),
        );
        true
    }

    pub(super) fn pattern_drop_locals(&self, pattern: &Pattern, locals: &mut Vec<LocalId>) {
        match pattern {
            Pattern::Binding { local, .. } => locals.push(*local),
            Pattern::BindingAt { local, pattern, .. } => {
                locals.push(*local);
                self.pattern_drop_locals(pattern, locals);
            }
            Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
                self.pattern_drop_locals(pattern, locals);
            }
            Pattern::Or {
                alternatives: patterns,
                ..
            } => {
                if let Some(pattern) = patterns.first() {
                    self.pattern_drop_locals(pattern, locals);
                }
            }
            Pattern::Tuple(fields)
            | Pattern::Adt { fields, .. }
            | Pattern::StdAdt { fields, .. } => {
                for (_, field) in fields {
                    self.pattern_drop_locals(field, locals);
                }
            }
            Pattern::Slice {
                prefix,
                rest,
                suffix,
                ..
            } => {
                // In the order the pattern writes them, which is the order they are declared.
                for pattern in prefix {
                    self.pattern_drop_locals(pattern, locals);
                }
                if let Some(rest) = rest {
                    self.pattern_drop_locals(&rest.pattern, locals);
                }
                for pattern in suffix {
                    self.pattern_drop_locals(pattern, locals);
                }
            }
            Pattern::Wildcard | Pattern::Literal { .. } | Pattern::Range { .. } => {}
        }
    }

    /// The locals the `let`s of an `if` condition bind, which live as long as the code the
    /// condition guards.
    pub(super) fn condition_drop_locals(&self, condition: &Expression) -> Vec<LocalId> {
        let mut locals = Vec::new();
        self.collect_condition_locals(condition, &mut locals);
        locals
    }

    fn collect_condition_locals(&self, condition: &Expression, locals: &mut Vec<LocalId>) {
        if let ExpressionKind::Let { pattern, .. } = &condition.kind {
            self.pattern_drop_locals(pattern, locals);
        } else if let ExpressionKind::Logical { lhs, rhs, .. } = &condition.kind {
            self.collect_condition_locals(lhs, locals);
            self.collect_condition_locals(rhs, locals);
        }
    }

    pub(super) fn statement_drop_locals(&self, statement: &IrStatement) -> Vec<LocalId> {
        let mut locals = Vec::new();
        if let IrStatement::Let { pattern, .. } = statement {
            self.pattern_drop_locals(pattern, &mut locals);
        }
        locals
    }

    pub(super) fn wrap_local_drops(
        &self,
        locals: &[LocalId],
        body: Vec<Statement<'a>>,
    ) -> Vec<Statement<'a>> {
        let finalizer: Vec<Statement<'a>> = locals
            .iter()
            .rev()
            .filter_map(|local| self.local_drop(*local))
            .collect();
        if finalizer.is_empty() {
            body
        } else {
            vec![self.cleanup(body, finalizer)]
        }
    }

    pub(super) fn reject_temporary(&self, expression: &Expression) -> bool {
        match self.drop_support(&expression.ty, &mut HashSet::new()) {
            DropSupport::None => false,
            DropSupport::Plain | DropSupport::Unsupported => {
                self.error(
                    expression.span,
                    format!(
                        "rydshift: a temporary of type `{}` is dropped here, and temporary drops are not generated yet",
                        self.drop_type_name(&expression.ty)
                    ),
                );
                true
            }
        }
    }

    pub(super) fn reject_borrowed_temporary(&self, place: &Expression) -> bool {
        place.place_step().is_none()
            && !matches!(place.kind, ExpressionKind::Temporary { .. })
            && self.reject_temporary(place)
    }

    /// Rejects a statement whose value has drop glue and is not held for its drop.
    pub(super) fn reject_discarded(&self, expression: &Expression) -> bool {
        let value = if let ExpressionKind::Scope { value, .. } = &expression.kind {
            value.as_ref()
        } else {
            expression
        };
        !matches!(value.kind, ExpressionKind::Temporary { .. }) && self.reject_temporary(expression)
    }

    pub(super) fn drop_type_name(&self, ty: &Type) -> String {
        match ty {
            Type::Adt(symbol, arguments) => {
                let name = self
                    .krate
                    .symbols
                    .get(*symbol)
                    .map_or_else(|| "unknown".to_string(), |symbol| symbol.name.clone());
                self.applied_drop_type_name(name, arguments)
            }
            Type::Std(std_type, arguments) => {
                self.applied_drop_type_name(format!("{std_type:?}"), arguments)
            }
            Type::Tuple(fields) => format!(
                "({})",
                fields
                    .iter()
                    .map(|field| self.drop_type_name(field))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Type::Array { element, length } => {
                let length = match length {
                    ArrayLength::Constant(length) => length.to_string(),
                    ArrayLength::Parameter(parameter) => parameter.name.clone(),
                };
                format!("[{}; {length}]", self.drop_type_name(element))
            }
            Type::Slice(element) => format!("[{}]", self.drop_type_name(element)),
            Type::Reference { mutable, pointee } => format!(
                "&{}{}",
                if *mutable { "mut " } else { "" },
                self.drop_type_name(pointee)
            ),
            Type::Parameter(parameter) => parameter.name.clone(),
            Type::Unit => "()".to_string(),
            Type::Never => "!".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Char => "char".to_string(),
            Type::Str => "str".to_string(),
            Type::Int(int) => format!("{int:?}").to_lowercase(),
            Type::Float(float) => format!("{float:?}").to_lowercase(),
            Type::Projection { .. } => "associated type".to_string(),
            Type::Function { .. } => "fn".to_string(),
            Type::TraitObject(_) => "dyn Trait".to_string(),
            Type::Host(host) => match &**host {
                HostType::Web(WebType::Interface(name)) => name.clone(),
                HostType::Web(WebType::Value) => "value".to_string(),
                HostType::Web(WebType::Function) => "function".to_string(),
                HostType::Web(WebType::Runtime { class, .. }) => match class {
                    WebClass::Promise => "promise",
                    WebClass::Worker => "worker",
                    WebClass::WorkerScope => "worker_scope",
                }
                .to_string(),
                HostType::Swift(_) => "Apple's type".to_string(),
            },
        }
    }

    fn applied_drop_type_name(&self, name: String, arguments: &[Type]) -> String {
        if arguments.is_empty() {
            return name;
        }
        format!(
            "{name}<{}>",
            arguments
                .iter()
                .map(|argument| self.drop_type_name(argument))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}

fn merge_support(left: DropSupport, right: DropSupport) -> DropSupport {
    match (left, right) {
        (DropSupport::Unsupported, _) | (_, DropSupport::Unsupported) => DropSupport::Unsupported,
        (DropSupport::Plain, _) | (_, DropSupport::Plain) => DropSupport::Plain,
        (DropSupport::None, DropSupport::None) => DropSupport::None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether the tagged value `read` reads, of `std_type`, is of a variant that holds a value.
    pub(super) fn tagged_holding(
        &self,
        read: &dyn Fn() -> JsExpression<'a>,
        std_type: StdType,
    ) -> JsExpression<'a> {
        let tests: Vec<_> = TaggedVariant::holding(std_type)
            .iter()
            .map(|variant| {
                self.js.binary(
                    self.js.member(read(), AdtField::Tag.as_str()),
                    BinaryOperator::StrictEquality,
                    self.js.string(variant.tag()),
                )
            })
            .collect();
        self.disjunction(tests)
    }
}
