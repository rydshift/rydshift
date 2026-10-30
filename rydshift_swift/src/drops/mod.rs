//! Drop glue: what dropping a value runs, as Rust runs it. A struct's or an enum's is its `Drop`
//! impl's `drop`, then the glue of each field of the value's variant in declaration order, which
//! the type's `_drop` runs; a tuple's, an array's and a collection's is each part's, in order.
//! Once one panics, the rest run as the panic unwinds (`drop_each`, and the runtime's `dropAll`).

use rydshift_ir::adt::{Adt, AdtKind};
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Captures, Type};

use crate::SwiftCodegen;
use crate::body::references::mut_ref;
use crate::runtime::{Runtime, panic_type};
use crate::swift::throws::may_throw;
use crate::swift::{
    Catch, Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};
use crate::types::{runtime_future_output, substituted};

mod shared;
mod standard;

/// The member of a type with glue that drops a value of it.
pub(crate) const DROP: &str = "_drop";

/// What dropping a value of a type runs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Glue {
    Nothing,
    Runs,
    /// Glue the Swift back end does not generate.
    Untranslated(&'static str),
    /// The glue of a type of the standard library's the Swift back end does not generate.
    UntranslatedStd(StdType),
}

impl Glue {
    fn and(self, other: Glue) -> Glue {
        match (self, other) {
            (Glue::Untranslated(what), _) | (_, Glue::Untranslated(what)) => {
                Glue::Untranslated(what)
            }
            (Glue::UntranslatedStd(std_type), _) | (_, Glue::UntranslatedStd(std_type)) => {
                Glue::UntranslatedStd(std_type)
            }
            (Glue::Runs, _) | (_, Glue::Runs) => Glue::Runs,
            (Glue::Nothing, Glue::Nothing) => Glue::Nothing,
        }
    }
}

impl SwiftCodegen<'_> {
    /// Whether a function value that captures `captures` is the runtime's `Owning`: what owns
    /// a value with glue, or may.
    pub(crate) fn owns(&self, captures: &Captures) -> bool {
        match captures {
            Captures::None => false,
            Captures::Owned(owned) => owned.iter().any(|part| self.glue(part) != Glue::Nothing),
            Captures::Unknown => true,
        }
    }

    /// What dropping a value of `ty` runs. A type parameter's is the function its item is handed
    /// that drops one, where the item may drop its values, and nothing otherwise.
    pub(crate) fn glue(&self, ty: &Type) -> Glue {
        self.glue_within(ty, &mut Vec::new())
    }

    fn glue_within(&self, ty: &Type, visiting: &mut Vec<Type>) -> Glue {
        if visiting.contains(ty) {
            return Glue::Nothing;
        }
        visiting.push(ty.clone());
        let glue = match ty {
            Type::Adt(symbol, arguments) => match self.context.index.adt(*symbol) {
                Some(adt) => {
                    let own = if adt.destructor.is_some() {
                        Glue::Runs
                    } else {
                        Glue::Nothing
                    };
                    let fields: Vec<Type> = adt
                        .fields()
                        .into_iter()
                        .flat_map(|fields| &fields.variants)
                        .flat_map(|variant| &variant.fields)
                        .map(|field| substituted(&field.ty, &adt.generics.params, arguments))
                        .collect();
                    let glue = own.and(self.parts_glue(&fields, visiting));
                    if glue == Glue::Runs && !adt.generics.params.is_empty() {
                        Glue::Untranslated("the drop of a generic type with a destructor")
                    } else if glue == Glue::Runs && adt.fields().is_none() {
                        Glue::Untranslated("the drop of a value an island keeps")
                    } else {
                        glue
                    }
                }
                None => Glue::Untranslated("the drop of a type of another crate"),
            },
            Type::Tuple(fields) => self.parts_glue(fields, visiting),
            Type::Array { element, .. } => self.glue_within(element, visiting),
            Type::Std(std_type, arguments) => self.std_glue(*std_type, arguments, visiting),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Slice(_)
            | Type::Projection { .. } => Glue::Nothing,
            // A `dyn Future` drops what its future holds; no other trait object owns its value.
            Type::TraitObject(_) => {
                if runtime_future_output(ty).is_some() {
                    Glue::Runs
                } else {
                    Glue::Nothing
                }
            }
            Type::Parameter(param) => {
                if self
                    .dropping
                    .borrow()
                    .iter()
                    .any(|(dropped, _)| dropped == param)
                {
                    Glue::Runs
                } else {
                    Glue::Nothing
                }
            }
            // A future of what Swift awaits cancels its task; any other value of the platform's
            // is Swift's to release.
            Type::Host(host) => match host.as_ref() {
                HostType::Swift(SwiftHostType::Pending { .. }) => Glue::Runs,
                HostType::Swift(
                    SwiftHostType::Class { .. }
                    | SwiftHostType::Existential { .. }
                    | SwiftHostType::Structure { .. }
                    | SwiftHostType::Error
                    | SwiftHostType::Platform
                    | SwiftHostType::MainThread
                    | SwiftHostType::Available(_)
                    | SwiftHostType::Opaque { .. },
                )
                | HostType::Web(_) => Glue::Nothing,
            },
            // A closure that owns a value with glue, and a `dyn Fn…`, is the runtime's `Owning`,
            // which drops what it owns.
            Type::Function { captures, .. } => match captures {
                Captures::None => Glue::Nothing,
                Captures::Owned(owned) => self.parts_glue(owned, visiting),
                Captures::Unknown => Glue::Runs,
            },
        };
        visiting.pop();
        glue
    }

    /// What dropping each of `parts` runs.
    fn parts_glue(&self, parts: &[Type], visiting: &mut Vec<Type>) -> Glue {
        parts.iter().fold(Glue::Nothing, |glue, part| {
            glue.and(self.glue_within(part, visiting))
        })
    }

    /// Whether a value of `ty` has glue to run, reporting at `span` glue that is not generated.
    pub(crate) fn has_glue(&self, ty: &Type, span: SpanId) -> Option<bool> {
        match self.glue(ty) {
            Glue::Nothing => Some(false),
            Glue::Runs => Some(true),
            Glue::Untranslated(what) => self.unsupported(Some(span), what),
            Glue::UntranslatedStd(std_type) => self.unsupported(
                Some(span),
                &format!("the drop of the standard library's `{std_type:?}`"),
            ),
        }
    }

    /// What drops `value`, of `ty`: nothing where it has no glue.
    pub(crate) fn drop_value(
        &self,
        ty: &Type,
        value: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        if !self.has_glue(ty, span)? {
            return Some(Vec::new());
        }
        Some(match ty {
            Type::Adt(..) => vec![Statement::Expression(
                Expression::TypeName(self.swift_type(ty, Some(span))?)
                    .member(DROP)
                    .call(vec![value])
                    .tried(),
            )],
            Type::Tuple(fields) => {
                let single = fields.len() == 1;
                let mut drops = Vec::new();
                for (index, field) in fields.iter().enumerate() {
                    let part = if single {
                        value.clone().member("_0")
                    } else {
                        value.clone().member(&index.to_string())
                    };
                    drops.push(self.drop_value(field, part, span)?);
                }
                drop_each(drops)
            }
            Type::Array { element, .. } => self.drop_all(element, value, span)?,
            Type::Std(std_type, arguments) => {
                self.std_drop(ty, *std_type, arguments, value, span)?
            }
            // A value of a type parameter is dropped by the function the item is handed.
            Type::Parameter(param) => {
                let dropping = self.dropping.borrow();
                let Some((_, function)) = dropping.iter().find(|(dropped, _)| dropped == param)
                else {
                    self.error(
                        span,
                        "rydshift: the drop of a type parameter with no function that drops one",
                    );
                    return None;
                };
                vec![Statement::Expression(
                    Expression::name(function).call(vec![value]).tried(),
                )]
            }
            // A future of what Swift awaits cancels its task, and a `dyn Future` drops its future.
            Type::Host(_) | Type::TraitObject(_) if runtime_future_output(ty).is_some() => {
                vec![Statement::Expression(
                    value.member("drop").call(Vec::new()).tried(),
                )]
            }
            Type::Function { .. } => vec![Statement::Expression(
                value.member("drop").call(Vec::new()).tried(),
            )],
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Slice(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => return self.no_glue(span),
        })
    }

    /// `iterator`, of items of `item`, as one that drops those the standard library drops,
    /// where they have a destructor.
    pub(crate) fn items_dropped(
        &self,
        iterator: Expression,
        item: &Type,
        span: SpanId,
    ) -> Option<Expression> {
        if !self.has_glue(item, span)? {
            return Some(iterator);
        }
        Some(
            iterator
                .member("dropping")
                .call(vec![self.dropping_closure(item, span)?]),
        )
    }

    /// A closure that drops the value of `ty` it is handed.
    pub(crate) fn dropping_closure(&self, ty: &Type, span: SpanId) -> Option<Expression> {
        Some(Expression::Closure {
            params: vec![("dropped".to_owned(), self.swift_type(ty, Some(span))?)],
            throws: Some(panic_type()),
            output: SwiftType::unit(),
            body: self.drop_value(ty, Expression::name("dropped"), span)?,
        })
    }

    /// The drop of a value whose type `has_glue` said has none.
    pub(super) fn no_glue(&self, span: SpanId) -> Option<Vec<Statement>> {
        self.error(span, "rydshift: drop glue of a type it has no glue for");
        None
    }

    /// Drops each element of the array `values`, in order.
    pub(super) fn drop_all(
        &self,
        element: &Type,
        values: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let ty = self.swift_type(element, Some(span))?;
        let glue = self.drop_value(element, Expression::name("element"), span)?;
        Some(vec![Statement::Expression(
            Runtime::Panics
                .value()
                .member("dropAll")
                .call(vec![
                    values,
                    Expression::Closure {
                        params: vec![("element".to_owned(), ty)],
                        throws: Some(panic_type()),
                        output: SwiftType::unit(),
                        body: glue,
                    },
                ])
                .tried(),
        )])
    }

    /// The `_drop` of `adt`, which has glue: its destructor on a variable of the value, then the
    /// glue of each field of its variant.
    pub(crate) fn adt_drop(
        &self,
        adt: &Adt,
        self_type: SwiftType,
        span: SpanId,
    ) -> Option<Declaration> {
        let Some(fields) = adt.fields() else {
            self.error(span, "rydshift: drop glue of a value an island keeps");
            return None;
        };
        let mut statements = Vec::new();
        let mut drops = Vec::new();
        let value = match adt.destructor {
            Some(destructor) => {
                let Some(path) = self.context.index.path(self.context.krate, destructor) else {
                    self.error(span, "rydshift: a destructor the crate does not have");
                    return None;
                };
                let callee = Expression::qualified(&path)?;
                statements.push(Statement::Var {
                    name: "place".to_owned(),
                    ty: Some(self_type.clone()),
                    value: Some(Expression::name("value")),
                });
                drops.push(vec![Statement::Expression(
                    callee
                        .call(vec![mut_ref(
                            Expression::name("place"),
                            self_type.clone(),
                            "written".to_owned(),
                        )])
                        .tried(),
                )]);
                Expression::name("place")
            }
            None => Expression::name("value"),
        };
        match fields.kind {
            AdtKind::Struct => {
                for variant in &fields.variants {
                    for (index, field) in variant.fields.iter().enumerate() {
                        let name = crate::items::field_name(field, index);
                        drops.push(self.drop_value(
                            &field.ty,
                            value.clone().member(&name),
                            span,
                        )?);
                    }
                }
            }
            AdtKind::Enum => {
                let mut cases = Vec::new();
                for variant in &fields.variants {
                    let mut parts = Vec::new();
                    let mut bindings = Vec::new();
                    for (index, field) in variant.fields.iter().enumerate() {
                        let name = format!("field{index}");
                        let dropped = self.drop_value(&field.ty, Expression::name(&name), span)?;
                        bindings.push((!dropped.is_empty()).then(|| name.clone()));
                        parts.push(dropped);
                    }
                    let then = drop_each(parts);
                    if !then.is_empty() {
                        cases.push(Statement::IfCase {
                            case: variant.name.clone(),
                            bindings,
                            value: value.clone(),
                            then,
                        });
                    }
                }
                drops.push(cases);
            }
        }
        statements.extend(drop_each(drops));
        Some(Declaration::Function(SwiftFunction {
            name: DROP.to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: vec![Param {
                label: None,
                name: "value".to_owned(),
                ty: self_type,
                inout: false,
            }],
            throws: Some(panic_type()),
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(statements),
        }))
    }
}

/// Runs each of `drops` in order, and once one panics, the rest as the panic unwinds: each but the
/// last in a `do` whose `catch` runs those after it through the runtime's `unwinding`.
pub(crate) fn drop_each(drops: Vec<Vec<Statement>>) -> Vec<Statement> {
    let drops: Vec<Vec<Statement>> = drops.into_iter().filter(|drop| !drop.is_empty()).collect();
    let mut statements = Vec::new();
    let mut remaining = drops.as_slice();
    while let Some((drop, after)) = remaining.split_first() {
        remaining = after;
        let rest: Vec<Statement> = after.iter().flatten().cloned().collect();
        if rest.is_empty() || !may_throw(drop) {
            statements.extend(drop.iter().cloned());
            continue;
        }
        statements.push(Statement::Do {
            label: None,
            body: drop.clone(),
            catch: Some(Catch {
                name: "dropping".to_owned(),
                thrown: panic_type(),
                body: vec![
                    Statement::Expression(Runtime::Panics.value().member("unwinding").call(vec![
                        Expression::name("dropping"),
                        Expression::Closure {
                            params: Vec::new(),
                            throws: Some(panic_type()),
                            output: SwiftType::unit(),
                            body: rest,
                        },
                    ])),
                    Statement::Throw(Expression::name("dropping")),
                ],
            }),
        });
    }
    statements
}
