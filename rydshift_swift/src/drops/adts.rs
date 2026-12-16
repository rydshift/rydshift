//! The glue of a struct or an enum of the crate's: its `_drop`, which runs its destructor on a
//! variable of the value, then the glue of each field of its variant. A generic type's `_drop` is
//! handed, as generic code is, the glue type of each type parameter whose values
//! it may drop and of each projection it holds, and hands its destructor those of the
//! destructor's impl. A value that stays in an island is the island's to drop, which its `_drop`
//! asks of it.

mod destructor;

use rustc_hash::FxHashSet;
use rydshift_ir::adt::{Adt, AdtKind, Opaque, Representation};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::generics::{GenericParamId, GenericParamKind};
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{Type, Tys};

use super::{DROP, Glue, drop_each};
use crate::SwiftCodegen;
use crate::drops::glues::{drop_glue_generic, drop_glue_parameter};
use crate::drops::projected::{Projected, ProjectedGlue};
use crate::generics::callables::{ErasedOf, erased};
use crate::generics::{Witnesses, drop_glue_value_name, type_params};
use crate::index::Owner;
use crate::island::wire::HANDLE;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};
use crate::types::substituted::substituted;

/// `adt` at its own parameters, and its projections of them.
fn own_type(adt: &Adt) -> Type {
    Type::Adt(
        adt.symbol,
        type_params(&adt.generics)
            .map(|param| Type::Parameter(param.id.clone()))
            .chain(adt.projections.iter().cloned())
            .collect(),
        Box::new(
            adt.generics
                .params
                .iter()
                .filter(|param| {
                    matches!(
                        param.kind,
                        rydshift_ir::generics::GenericParamKind::Const(_)
                    )
                })
                .map(|param| ConstArgument::Parameter(param.id.clone()))
                .collect(),
        ),
    )
}

/// What a type's `_drop` is handed for each projection it holds: the glue of the projection.
fn projected_glues(adt: &Adt) -> Vec<Projected> {
    adt.projections
        .iter()
        .enumerate()
        .map(|(index, projection)| Projected {
            projection: projection.clone(),
            glue: ProjectedGlue::Handed {
                param: format!("dropProjected{index}"),
                glue: format!("DropProjected{index}"),
            },
        })
        .collect()
}

/// The types of the fields of every variant of `adt`, at its own parameters.
fn declared_fields(adt: &Adt) -> Vec<Type> {
    adt.fields()
        .into_iter()
        .flat_map(|fields| &fields.variants)
        .flat_map(|variant| &variant.fields)
        .map(|field| field.ty.clone())
        .collect()
}

/// What a value of `adt` runs of its own before its fields: its destructor, where it has one.
fn destructor_glue(adt: &Adt) -> Glue {
    if adt.destructor.is_some() {
        Glue::Runs
    } else {
        Glue::Nothing
    }
}

impl SwiftCodegen<'_> {
    /// What dropping a value of `adt` at `arguments` runs. A value that stays in an island is
    /// dropped there, through the export that releases it, which a type has where some island
    /// function gives a value of it.
    pub(super) fn adt_glue(
        &self,
        adt: &Adt,
        (arguments, constants): (&[Type], &[ConstArgument]),
        visiting: &mut FxHashSet<Type>,
    ) -> Glue {
        // A value of a `Copy` type is freed when nothing reaches it, by what holds its handle.
        if let Representation::Opaque(opaque) = &adt.representation {
            return if opaque.drop.is_some() && opaque.copy.is_none() {
                Glue::Runs
            } else {
                Glue::Nothing
            };
        }
        let has_type_params = type_params(&adt.generics).next().is_some();
        let glue = if destructor_glue(adt) == Glue::Runs {
            Glue::Runs
        } else if let Some(fields) = adt.fields() {
            let mut found = Glue::Nothing;
            'variants: for variant in &fields.variants {
                for field in &variant.fields {
                    let field_ty = adt.field_type(&field.ty, arguments, constants);
                    if self.glue_within(&field_ty, visiting) == Glue::Runs {
                        found = Glue::Runs;
                        break 'variants;
                    }
                }
            }
            found
        } else {
            Glue::Nothing
        };
        if glue != Glue::Runs || !has_type_params {
            return glue;
        }
        if adt.destructor.is_some()
            && adt
                .destructor
                .and_then(|destructor| self.destructor_impl(destructor))
                .is_none()
        {
            self.error_unplaced(
                "rydshift: a type declares a destructor that is in no impl of the crate's",
            );
            return Glue::Nothing;
        }
        // The value is dropped by its type's `_drop`, which the type has where its glue at its
        // own parameters is generated.
        match self.declared_glue(adt, visiting) {
            Glue::Runs => Glue::Runs,
            Glue::Nothing => {
                self.error_unplaced(
                    "rydshift: a generic type's concrete glue runs when its declared glue does not",
                );
                Glue::Nothing
            }
        }
    }

    /// What the `_drop` of `adt`, a generic type, runs: its glue at its own parameters, each
    /// dropped by the function it is handed. Each `_drop` being followed is marked in `visiting`
    /// by its type without arguments, which no generic type has; one met again counts as running
    /// glue, as the one following it decides.
    fn declared_glue(&self, adt: &Adt, visiting: &FxHashSet<Type>) -> Glue {
        let marker = Type::Adt(adt.symbol, Tys::new(Vec::new()), Box::default());
        if visiting.contains(&marker) {
            return Glue::Runs;
        }
        // The parts are followed apart from the types being dropped around it, whose parameters
        // are not the type's.
        let mut following: FxHashSet<Type> = visiting
            .iter()
            .filter(|ty| self.is_followed(ty))
            .cloned()
            .collect();
        let top_level = following.is_empty();
        if top_level && let Some(&cached) = self.glue_cache.borrow().declared.get(&adt.symbol) {
            return cached;
        }
        following.insert(marker);
        let erased = self.erased.replace(erased(&adt.generics, ErasedOf::Parent));
        let outer = self.dropping.replace(self.type_dropping(adt));
        let projected = self.projected.replace(projected_glues(adt));
        let glue = if destructor_glue(adt) == Glue::Runs {
            Glue::Runs
        } else {
            let fields = declared_fields(adt);
            self.parts_glue(&fields, &mut following)
        };
        self.dropping.replace(outer);
        self.projected.replace(projected);
        self.erased.replace(erased);
        if top_level {
            self.glue_cache
                .borrow_mut()
                .declared
                .insert(adt.symbol, glue);
        }
        glue
    }

    /// Whether `ty` marks a `_drop` being followed.
    fn is_followed(&self, ty: &Type) -> bool {
        matches!(ty, Type::Adt(symbol, arguments, _)
            if arguments.is_empty()
                && self
                    .context
                    .index
                    .adt(*symbol)
                    .is_some_and(|adt| type_params(&adt.generics).next().is_some()))
    }

    /// The impl of `Drop` whose method `destructor` is.
    pub(super) fn destructor_impl(&self, destructor: SymbolId) -> Option<&Impl> {
        match self.context.index.function(destructor)? {
            (Owner::TraitImpl(implementation), _) => Some(implementation),
            (Owner::Module | Owner::Inherent(_) | Owner::Trait(_), _) => None,
        }
    }

    /// The type parameters of `adt` whose values its `_drop` may drop, each with the parameter of
    /// its `_drop` that drops one.
    fn type_dropping(&self, adt: &Adt) -> Vec<(GenericParamId, String)> {
        self.type_dropped_params(&adt.generics)
            .into_iter()
            .map(|param| (param.id.clone(), drop_glue_value_name(&param.id)))
            .collect()
    }

    /// What drops `value`, of `ty`, the type `symbol` names at `arguments`, which has glue: its
    /// `_drop`, handed the glue type of each argument whose parameter's values may be dropped.
    pub(super) fn adt_drop_call(
        &self,
        ty: &Type,
        symbol: SymbolId,
        arguments: &[Type],
        const_arguments: &[ConstArgument],
        value: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let Some(adt) = self.context.index.adt(symbol) else {
            return self.no_glue(span);
        };
        if arguments.len()
            != adt
                .type_argument_count()
                .saturating_add(adt.projections.len())
        {
            self.error(
                span,
                "rydshift: the drop of a type without an argument of each of its parameters",
            );
            return None;
        }
        let mut handed = vec![value];
        handed.extend(
            self.const_argument_kinds(const_arguments, span)?
                .into_iter()
                .map(Expression::Metatype),
        );
        for param in self.type_dropped_params(&adt.generics) {
            let argument = substituted(
                &Type::Parameter(param.id.clone()),
                &adt.generics.params,
                arguments,
            );
            handed.push(Expression::Metatype(self.drop_glue_type(&argument, span)?));
        }
        for projected in arguments
            .get(adt.type_argument_count()..)
            .unwrap_or_default()
        {
            handed.push(Expression::Metatype(self.drop_glue_type(projected, span)?));
        }
        Some(vec![Statement::Expression(
            Expression::TypeName(self.swift_type(ty, Some(span))?)
                .member(DROP)
                .call(handed)
                .tried(),
        )])
    }

    /// The `_drop` of `adt`, where dropping a value of it at its own parameters runs glue. A
    /// generic type has none where that glue is not generated, and a value of it with glue is
    /// refused where it is dropped.
    pub(crate) fn type_drop(&self, adt: &Adt, span: SpanId) -> Option<Option<Declaration>> {
        let erased = self.erased.replace(erased(&adt.generics, ErasedOf::Parent));
        let outer = self.dropping.replace(self.type_dropping(adt));
        let projected = self.projected.replace(projected_glues(adt));
        let consts = self.consts.replace(SwiftCodegen::held_consts(
            adt.generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Const(_))),
        ));
        let declared = self.type_drop_within(adt, span);
        self.consts.replace(consts);
        self.dropping.replace(outer);
        self.projected.replace(projected);
        self.erased.replace(erased);
        declared
    }

    fn type_drop_within(&self, adt: &Adt, span: SpanId) -> Option<Option<Declaration>> {
        let own = own_type(adt);
        let runs = if type_params(&adt.generics).next().is_none() {
            self.has_glue(&own, span)?
        } else {
            self.glue(&own) == Glue::Runs
        };
        if !runs {
            return Some(None);
        }
        self.adt_drop(adt, span).map(Some)
    }

    /// The `_drop` of `adt`, which has glue: its destructor on a variable of the value, then the
    /// glue of each field of its variant. It takes the value, then the glue type
    /// of each type parameter whose values it may drop.
    fn adt_drop(&self, adt: &Adt, span: SpanId) -> Option<Declaration> {
        let fields = match &adt.representation {
            Representation::Fields(fields) => fields,
            Representation::Opaque(opaque) => return self.released(adt, opaque, span),
        };
        let self_type = SwiftType::Conforming;
        let mut statements = Vec::new();
        let mut drops = Vec::new();
        let value = match adt.destructor {
            Some(destructor) => {
                statements.push(Statement::Var {
                    name: "place".to_owned(),
                    ty: Some(self_type.clone()),
                    value: Some(Expression::name("value")),
                });
                drops.push(vec![self.destructor_call(
                    adt,
                    destructor,
                    Expression::name("place"),
                    span,
                )?]);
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
                    // The destructor a case keeps follows its fields.
                    if self.kept_destructor_impl(adt).is_some() {
                        bindings.push(None);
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
        let Witnesses {
            generics,
            requirements,
            params,
        } = self.drop_parameters(adt, span)?;
        Some(Declaration::Function(SwiftFunction {
            name: DROP.to_owned(),
            is_static: true,
            generics,
            params,
            throws: Some(panics()),
            output: SwiftType::unit(),
            requirements,
            body: Some(statements),
        }))
    }

    /// What the `_drop` of `adt` takes: the value, then the kind of each const parameter, the
    /// glue type of each type parameter whose values it may drop, and that of each projection.
    fn drop_parameters(&self, adt: &Adt, span: SpanId) -> Option<Witnesses> {
        let mut params = vec![Param {
            escaping: true,
            label: None,
            name: "value".to_owned(),
            ty: SwiftType::Conforming,
            inout: false,
        }];
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        let const_params: Vec<_> = adt
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
            .collect();
        let (const_generics, const_requirements) =
            self.const_generics(const_params.iter().copied(), span)?;
        generics.extend(const_generics);
        requirements.extend(const_requirements);
        for param in const_params {
            params.push(Param {
                escaping: true,
                label: None,
                name: crate::types::parameter(&param.id),
                ty: SwiftType::Metatype(Box::new(crate::items::consts::const_kind(&param.id))),
                inout: false,
            });
        }
        for (param, name) in self.dropping.borrow().iter() {
            let (generic, requirement) = drop_glue_generic(param);
            generics.push(generic);
            requirements.push(requirement);
            params.push(Param {
                escaping: true,
                label: None,
                name: name.clone(),
                ty: SwiftType::Metatype(Box::new(drop_glue_parameter(param))),
                inout: false,
            });
        }
        let mut projected = Witnesses {
            generics,
            requirements,
            params: Vec::new(),
        };
        self.projected_drop_generics(&mut projected, span)?;
        let Witnesses {
            generics,
            requirements,
            ..
        } = projected;
        params.extend(self.projected_drop_params());
        Some(Witnesses {
            generics,
            requirements,
            params,
        })
    }

    /// The `_drop` of a type whose values stay in an island: the island drops the value whose
    /// handle it is handed, through the type's drop export. It takes what any `_drop` of the type
    /// does, as its callers hand it.
    fn released(&self, adt: &Adt, opaque: &Opaque, span: SpanId) -> Option<Declaration> {
        let Some(export) = &opaque.drop else {
            self.error(span, "rydshift: drop glue of a value an island keeps");
            return None;
        };
        let release = self.island_release(export, Expression::name("value").member(HANDLE))?;
        let Witnesses {
            generics,
            requirements,
            params,
        } = self.drop_parameters(adt, span)?;
        Some(Declaration::Function(SwiftFunction {
            name: DROP.to_owned(),
            is_static: true,
            generics,
            params,
            throws: Some(panics()),
            output: SwiftType::unit(),
            requirements,
            body: Some(vec![release]),
        }))
    }
}
