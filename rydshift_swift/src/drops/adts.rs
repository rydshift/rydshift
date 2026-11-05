//! The glue of a struct or an enum of the crate's: its `_drop`, which runs its destructor on a
//! variable of the value, then the glue of each field of its variant. A generic type's `_drop` is
//! handed, as generic code is, the glue type of each type parameter whose values
//! it may drop and of each projection it holds, and hands its destructor those of the
//! destructor's impl. A value that stays in an island is the island's to drop, which its `_drop`
//! asks of it.

use rydshift_ir::adt::{Adt, AdtKind, Opaque, Representation};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::{DROP, Glue, KEPT_DESTRUCTOR, drop_each};
use crate::SwiftCodegen;
use crate::body::references::mut_ref;
use crate::drops::glues::{drop_glue_generic, drop_glue_parameter};
use crate::drops::projected::{Projected, ProjectedGlue};
use crate::generics::{Witnesses, drop_glue_value_name, type_params};
use crate::index::Owner;
use crate::island::wire::HANDLE;
use crate::items::inout::member_place;
use crate::runtime::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};
use crate::types::substituted;

/// `adt` at its own parameters, and its projections of them.
fn own_type(adt: &Adt) -> Type {
    Type::Adt(
        adt.symbol,
        type_params(&adt.generics)
            .map(|param| Type::Parameter(param.id.clone()))
            .chain(adt.projections.iter().cloned())
            .collect(),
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
    pub(super) fn adt_glue(&self, adt: &Adt, arguments: &[Type], visiting: &mut Vec<Type>) -> Glue {
        if let Representation::Opaque(opaque) = &adt.representation {
            return if opaque.drop.is_some() {
                Glue::Runs
            } else {
                Glue::Nothing
            };
        }
        let fields: Vec<Type> = declared_fields(adt)
            .iter()
            .map(|field| adt.field_type(field, arguments))
            .collect();
        let glue = destructor_glue(adt).and(self.parts_glue(&fields, visiting));
        if glue != Glue::Runs {
            return glue;
        }
        if type_params(&adt.generics).next().is_none() {
            return glue;
        }
        if let Some(what) = self.untranslated_destructor(adt) {
            return Glue::Untranslated(what);
        }
        // The value is dropped by its type's `_drop`, which the type has where its glue at its
        // own parameters is generated.
        match self.declared_glue(adt, visiting) {
            Glue::Runs => Glue::Runs,
            Glue::Nothing => {
                Glue::Untranslated("the drop of a generic type whose own glue it cannot follow")
            }
            untranslated @ (Glue::Untranslated(_) | Glue::UntranslatedStd(_)) => untranslated,
        }
    }

    /// What the `_drop` of `adt`, a generic type, runs: its glue at its own parameters, each
    /// dropped by the function it is handed. Each `_drop` being followed is marked in `visiting`
    /// by its type without arguments, which no generic type has; one met again counts as running
    /// glue, as the one following it decides.
    fn declared_glue(&self, adt: &Adt, visiting: &[Type]) -> Glue {
        let marker = Type::Adt(adt.symbol, Vec::new());
        if visiting.contains(&marker) {
            return Glue::Runs;
        }
        // The parts are followed apart from the types being dropped around it, whose parameters
        // are not the type's.
        let mut following: Vec<Type> = visiting
            .iter()
            .filter(|ty| self.is_followed(ty))
            .cloned()
            .collect();
        following.push(marker);
        let outer = self.dropping.replace(self.type_dropping(adt));
        let projected = self.projected.replace(projected_glues(adt));
        let fields = declared_fields(adt);
        let glue = destructor_glue(adt).and(self.parts_glue(&fields, &mut following));
        self.dropping.replace(outer);
        self.projected.replace(projected);
        glue
    }

    /// Whether `ty` marks a `_drop` being followed.
    fn is_followed(&self, ty: &Type) -> bool {
        matches!(ty, Type::Adt(symbol, arguments)
            if arguments.is_empty()
                && self
                    .context
                    .index
                    .adt(*symbol)
                    .is_some_and(|adt| type_params(&adt.generics).next().is_some()))
    }

    /// Why the destructor of `adt`, a generic type, is not called: its impl is handed what no
    /// witness carries.
    fn untranslated_destructor(&self, adt: &Adt) -> Option<&'static str> {
        let destructor = adt.destructor?;
        let Some(implementation) = self.destructor_impl(destructor) else {
            return Some("the drop of a type whose destructor is in no impl of the crate's");
        };
        let bounds = &implementation.generics.bounds;
        let unwitnessed = bounds.iter().any(|bound| {
            !matches!(bound.trait_id, TraitId::Std(std_trait) if std_trait.is_marker())
                && !self.witnessed(bound)
        });
        unwitnessed.then_some(
            "the drop of a generic type whose `Drop` impl has a bound by a trait that is no marker",
        )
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
        let outer = self.dropping.replace(self.type_dropping(adt));
        let projected = self.projected.replace(projected_glues(adt));
        let declared = self.type_drop_within(adt, span);
        self.dropping.replace(outer);
        self.projected.replace(projected);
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
            Representation::Opaque(opaque) => return self.released(opaque, span),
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
        let mut params = vec![Param {
            label: None,
            name: "value".to_owned(),
            ty: self_type,
            inout: false,
        }];
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        for (param, name) in self.dropping.borrow().iter() {
            let (generic, requirement) = drop_glue_generic(param);
            generics.push(generic);
            requirements.push(requirement);
            params.push(Param {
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

    /// The `_drop` of a type whose values stay in an island: the island drops the value whose
    /// handle it is handed, through the type's drop export.
    fn released(&self, opaque: &Opaque, span: SpanId) -> Option<Declaration> {
        let Some(export) = &opaque.drop else {
            self.error(span, "rydshift: drop glue of a value an island keeps");
            return None;
        };
        let release = self.island_release(export, Expression::name("value").member(HANDLE))?;
        Some(Declaration::Function(SwiftFunction {
            name: DROP.to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: vec![Param {
                label: None,
                name: "value".to_owned(),
                ty: SwiftType::Conforming,
                inout: false,
            }],
            throws: Some(panics()),
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(vec![release]),
        }))
    }

    /// The call of `destructor`, the `drop` of `adt`'s `Drop` impl, on `place`, a variable of the
    /// value: the method of the impl's witness at the type's parameters, or the destructor the
    /// value keeps, handed the value's place and the glue type of each of the
    /// impl's parameters whose values it may drop.
    fn destructor_call(
        &self,
        adt: &Adt,
        destructor: SymbolId,
        place: Expression,
        span: SpanId,
    ) -> Option<Statement> {
        let (Some(implementation), Some(path)) = (
            self.destructor_impl(destructor),
            self.context.index.path(self.context.krate, destructor),
        ) else {
            self.error(span, "rydshift: a destructor the crate does not have");
            return None;
        };
        let Some((method, witness)) = path.split_last() else {
            self.error(span, "rydshift: a destructor the crate does not have");
            return None;
        };
        // The impl may name the type's parameters in another order than the type does.
        let of_type = |param: &GenericParamId| -> Option<Type> {
            Some(Type::Parameter(self.destructor_param(
                adt,
                implementation,
                param,
                span,
            )?))
        };
        // A value of a struct whose impl is handed witnesses keeps the destructor made where it
        // was built.
        if self.kept_destructor_impl(adt).is_some() {
            let place_ref = mut_ref(place.clone(), SwiftType::Conforming, "written".to_owned());
            return Some(Statement::Expression(
                place.member(KEPT_DESTRUCTOR).call(vec![place_ref]).tried(),
            ));
        }
        // The destructor takes the value's place `inout` where it can, and a reference to it
        // otherwise, as a destructor generic at the value's parameters does.
        let takes_place = self
            .context
            .index
            .function(destructor)
            .is_some_and(|(_, function)| member_place(self.context, function, 0).is_some());
        let mut handed = vec![if takes_place {
            Expression::InOut(Box::new(place))
        } else {
            mut_ref(place, SwiftType::Conforming, "written".to_owned())
        }];
        for param in self.type_dropped_params(&implementation.generics) {
            handed.push(Expression::Metatype(
                self.drop_glue_type(&of_type(&param.id)?, span)?,
            ));
        }
        let mut arguments = Vec::new();
        for param in type_params(&implementation.generics).filter(|param| !param.id.is_self) {
            arguments.push(self.swift_type(&of_type(&param.id)?, Some(span))?);
        }
        Some(Statement::Expression(
            Expression::TypeName(SwiftType::Named {
                path: witness.to_vec(),
                arguments,
            })
            .member(method)
            .call(handed)
            .tried(),
        ))
    }
}
