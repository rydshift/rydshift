//! What the witnesses of a trait object are generic at, and the types of the object at those
//! generics.

use rydshift_ir::generics::{
    GenericParamId, ParamOwner, Placeholder, ProjectionEquality, TraitRef,
};
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Type};

use super::super::param;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::objects::shape::{ObjectMember, ObjectShape, fixing, opened_object};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Generic, Relation, Requirement,
    Statement, Type as SwiftType,
};
use crate::witnesses::shared_impls::Witnessed;

/// What the generics of an object's witness for the types its vtable leaves open are named by.
const ASSOCIATED_GENERIC: &str = "ObjectAssociated";

impl SwiftCodegen<'_> {
    /// What the witnesses of `shape`'s object are generic at: the types its vtable leaves open,
    /// the glue of each it drops, and the impl of each bound of its associated types.
    pub(in crate::items::objects::declaration) fn object_witness_generics(
        &self,
        shape: &ObjectShape<'_>,
        place: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>)> {
        let (mut generics, mut requirements) = witness_generics(shape);
        let opened = owner_opened(shape);
        for bound in self.object_associated_bounds(shape)? {
            let (fixed, projections) = self.fixed_object_bound(shape, &opened, &bound);
            let name = associated_bound_generic(bound.associated, bound.position);
            generics.push(Generic {
                name: name.clone(),
                conforms: Some(self.witness_protocol(fixed.trait_id, place)?),
            });
            requirements.extend(self.bound_requirements(
                &SwiftType::named(&name, &[]),
                &fixed,
                &projections,
                place,
            )?);
            // The glue of each value the bound gives that the protocol asks the witness to drop.
            for (index, dropped) in self
                .object_bound_drops(shape, &bound, &SwiftType::named(&name, &[]), place)?
                .into_iter()
                .enumerate()
            {
                let glue = associated_bound_drop_generic(bound.associated, bound.position, index);
                generics.push(Generic {
                    name: glue.clone(),
                    conforms: Some(Runtime::DropGlue.ty(Vec::new())),
                });
                requirements.push(Requirement {
                    left: SwiftType::named(&glue, &[]).member(VALUE, Vec::new()),
                    relation: Relation::Same,
                    right: dropped.value,
                });
            }
        }
        // The impl of each bound of other than `Self` its trait and the supertraits its
        // namespace declares witnesses of declare.
        for reached in &self.parameter_bounds(shape, place)? {
            let name = parameter_bound_generic(reached.generic);
            if !generics.iter().any(|generic| generic.name == name) {
                generics.push(Generic {
                    name: name.clone(),
                    conforms: Some(self.witness_protocol(reached.bound.trait_id, place)?),
                });
            }
            for requirement in self.bound_requirements(
                &SwiftType::named(&name, &[]),
                &reached.bound,
                &reached.projections,
                place,
            )? {
                if !requirements.contains(&requirement) {
                    requirements.push(requirement);
                }
            }
            for equality in &reached.erased {
                let Type::Projection { associated, .. } = &equality.projection else {
                    continue;
                };
                requirements.push(Requirement {
                    left: SwiftType::named(&name, &[])
                        .member(&self.associated_name(associated)?, Vec::new()),
                    relation: Relation::Same,
                    right: self.written_by_protocol(reached, &equality.value, place)?,
                });
            }
        }
        // The protocols the witnesses conform to hold an impl two of them name to be one.
        let mut scope: Vec<Witnessed> = Vec::new();
        for (bound, witness) in self.object_witness_bound_generics(shape, place)? {
            if !scope.iter().any(|known| known.witness == witness) {
                scope.push(Witnessed { witness, bound });
            }
        }
        requirements.extend(
            self.shared_impls(&[], &scope, None, place)?
                .into_iter()
                .map(|(_, requirement)| requirement),
        );
        // The impl of `Iterator` of what each held `IntoIterator` supertrait makes.
        for iterable in self.reached_iterables(shape, &opened, place)? {
            let Some(iterator) = iterable.types.iterator() else {
                self.error(
                    place,
                    "rydshift: a trait object without the type it binds its trait's associated type to",
                );
                return None;
            };
            let projections = iterable
                .types
                .item
                .iter()
                .map(|item| ProjectionEquality {
                    projection: Type::Projection {
                        trait_ref: Box::new(iterator.clone()),
                        associated: AssociatedTypeId::Std(StdAssociatedType::Item),
                    },
                    value: item.clone(),
                })
                .collect::<Vec<_>>();
            generics.push(Generic {
                name: iterable.generic.clone(),
                conforms: Some(self.witness_protocol(iterator.trait_id, place)?),
            });
            requirements.extend(self.bound_requirements(
                &SwiftType::named(&iterable.generic, &[]),
                &iterator,
                &projections,
                place,
            )?);
        }
        Some((generics, requirements))
    }
}

impl SwiftCodegen<'_> {
    /// Each bound of an associated type of `shape`'s trait, and each of a parameter of it and of
    /// its supertraits, at the generics of the object's witnesses, with the generic that is its
    /// impl.
    pub(in crate::items::objects::declaration) fn object_witness_bound_generics(
        &self,
        shape: &ObjectShape<'_>,
        place: SpanId,
    ) -> Option<Vec<(TraitRef, SwiftType)>> {
        let opened = owner_opened(shape);
        let associated = self
            .object_associated_bounds(shape)?
            .into_iter()
            .map(|bound| {
                let (fixed, _) = self.fixed_object_bound(shape, &opened, &bound);
                let generic = associated_bound_generic(bound.associated, bound.position);
                (fixed, SwiftType::named(&generic, &[]))
            });
        let parameters = self
            .parameter_bounds(shape, place)?
            .into_iter()
            .map(|reached| {
                let generic = parameter_bound_generic(reached.generic);
                (reached.bound, SwiftType::named(&generic, &[]))
            });
        Some(associated.chain(parameters).collect())
    }
}

/// What the witnesses of `shape`'s object are generic at of its types: those its trait does not
/// bind itself, and the glue of each of those it drops.
fn witness_generics(shape: &ObjectShape<'_>) -> (Vec<Generic>, Vec<Requirement>) {
    let open = || {
        shape
            .associated
            .iter()
            .enumerate()
            .filter(|(_, associated)| associated.bound.is_none())
    };
    let mut generics = open()
        .map(|(index, _)| Generic {
            name: associated_generic_usize(index),
            conforms: None,
        })
        .collect::<Vec<_>>();
    let mut requirements = Vec::new();
    for (index, associated) in open() {
        if associated.needs_drop {
            let glue = associated_drop_generic(index);
            generics.push(Generic {
                name: glue.clone(),
                conforms: Some(Runtime::DropGlue.ty(Vec::new())),
            });
            requirements.push(Requirement {
                left: SwiftType::named(&glue, &[]).member(VALUE, Vec::new()),
                relation: Relation::Same,
                right: SwiftType::named(&associated_generic_usize(index), &[]),
            });
        }
    }
    (generics, requirements)
}

/// The generic of an object's witness that is the impl of the bound of other than `Self` at
/// `index` of those its trait and its supertraits declare (`parameter_bounds`).
pub(super) fn parameter_bound_generic(index: usize) -> String {
    format!("ObjectParameterBound{index}")
}

pub(super) fn associated_generic_usize(index: usize) -> String {
    format!("{ASSOCIATED_GENERIC}{index}")
}

/// Whether `parameter`, a placeholder, is a generic an object's witness has for a type its vtable
/// leaves open.
pub(crate) fn witness_generic(parameter: &GenericParamId) -> bool {
    parameter
        .name
        .strip_prefix(ASSOCIATED_GENERIC)
        .is_some_and(|index| index.parse::<usize>().is_ok())
}

/// The generic of an object's witness that is the impl of the bound at `position` of its
/// associated type at `index`.
pub(super) fn associated_bound_generic(index: usize, position: usize) -> String {
    format!("ObjectAssociatedBound{index}_{position}")
}

/// The generic of an object's witness that is the glue of the value at `index` among those the
/// bound at `position` of its associated type at `associated` gives.
pub(super) fn associated_bound_drop_generic(
    associated: usize,
    position: usize,
    index: usize,
) -> String {
    format!("ObjectAssociatedBoundDrop{associated}_{position}_{index}")
}

pub(super) fn associated_drop_generic(index: usize) -> String {
    format!("ObjectAssociatedDrop{index}")
}

pub(super) fn associated_drop_implementation(name: &str, glue: SwiftType) -> Declaration {
    dropping_implementation(name, SwiftType::named(name, &[]), Some(glue))
}

/// The witness's `_drop{name}`, which drops a value of `dropped` by `glue`, or nothing of a type
/// with no glue.
pub(super) fn dropping_implementation(
    name: &str,
    dropped: SwiftType,
    glue: Option<SwiftType>,
) -> Declaration {
    Declaration::Function(SwiftFunction {
        name: crate::witnesses::associated::associated_drop(name),
        is_static: true,
        generics: Vec::new(),
        params: vec![param("param0", dropped)],
        throws: Some(panics()),
        output: SwiftType::unit(),
        requirements: Vec::new(),
        body: Some(
            glue.into_iter()
                .map(|glue| {
                    Statement::Expression(
                        Expression::TypeName(glue)
                            .member("drop")
                            .call(vec![Expression::name("param0")])
                            .tried(),
                    )
                })
                .collect(),
        ),
    })
}

fn owner_generic(index: usize) -> Type {
    Type::Parameter(GenericParamId {
        index: 0,
        name: associated_generic_usize(index),
        is_self: false,
        owner: ParamOwner::Placeholder(Placeholder::ObjectMember),
    })
}

/// The type of `owner`'s object at `index` among its open types: the generic of its witness, or
/// what the trait binds it to, of those generics.
pub(super) fn owner_member(owner: &ObjectShape<'_>, index: usize) -> Type {
    match owner
        .associated
        .get(index)
        .and_then(|associated| associated.bound.as_ref())
    {
        Some(bound) => {
            let open = opened_object(
                owner.symbol,
                &owner.associated,
                &owner.parameters,
                |open, _| owner_generic(open),
            );
            fixing(bound, owner.symbol, &owner.associated, &open)
        }
        None => owner_generic(index),
    }
}

/// The object of `owner`'s trait, its open types the generics of its witness.
pub(crate) fn owner_opened(owner: &ObjectShape<'_>) -> TraitObject {
    opened_object(
        owner.symbol,
        &owner.associated,
        &owner.parameters,
        |index, _| owner_member(owner, index),
    )
}

impl SwiftCodegen<'_> {
    /// What `shape`'s trait's protocol writes the items of its iterator supertrait as, where the
    /// trait fixes them at a parameter it erases.
    pub(super) fn erased_items(
        &self,
        shape: &ObjectShape<'_>,
        trait_item: &Trait,
        span: Option<SpanId>,
    ) -> Option<Option<SwiftType>> {
        let erased_parameters = self.erased_trait_parameters(shape);
        let Some(parameter) = trait_item.generics.projections.iter().find_map(|equality| {
            if let Type::Projection {
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
                trait_ref,
            } = &equality.projection
                && matches!(&trait_ref.self_ty, Type::Parameter(id) if id.is_self)
                && let Type::Parameter(parameter) = &equality.value
                && erased_parameters.contains(parameter)
            {
                Some(parameter.clone())
            } else {
                None
            }
        }) else {
            return Some(None);
        };
        Some(Some(self.in_trait_scope(shape, || {
            self.swift_type(&Type::Parameter(parameter), span)
        })?))
    }

    /// Each of `owner`'s members that is a parameter the owner's trait erases, by the name its
    /// witness writes it as, with what the owner's protocol writes it as, which a supertrait's
    /// witness writes it as too.
    pub(in crate::items::objects::declaration) fn owner_erased_members(
        &self,
        owner: &ObjectShape<'_>,
        span: Option<SpanId>,
    ) -> Option<Vec<(String, SwiftType)>> {
        let erased_parameters = self.erased_trait_parameters(owner);
        let mut erased = Vec::new();
        for (index, member) in owner.associated.iter().enumerate() {
            if let ObjectMember::Parameter(_, parameter) = &member.id
                && erased_parameters.contains(parameter)
                && let SwiftType::Named { path, arguments } =
                    self.swift_type(&owner_member(owner, index), span)?
                && let [name] = path.as_slice()
                && arguments.is_empty()
            {
                let written = self.in_trait_scope(owner, || {
                    self.swift_type(&Type::Parameter(parameter.clone()), span)
                })?;
                erased.push((name.clone(), written));
            }
        }
        Some(erased)
    }
}

/// The position among `owner`'s open types of `ty`, where it is one of the generics of its witness.
pub(super) fn owner_associated(owner: &ObjectShape<'_>, ty: &Type) -> Option<usize> {
    owner_member_index(owner, ty).filter(|index| {
        owner
            .associated
            .get(*index)
            .is_some_and(|associated| associated.needs_drop)
    })
}

/// The position among `owner`'s types of `ty`, where it is the member its witness writes there,
/// whatever its witness is handed for it.
pub(crate) fn owner_member_index(owner: &ObjectShape<'_>, ty: &Type) -> Option<usize> {
    let Type::Parameter(parameter) = ty else {
        return None;
    };
    (0..owner.associated.len()).find(|index| {
        parameter.owner == ParamOwner::Placeholder(Placeholder::ObjectMember)
            && parameter.name == associated_generic_usize(*index)
    })
}

/// `value` as `form`, which it is where it is the form the owner's protocol writes of a parameter
/// its trait erases.
pub(super) fn same_form(value: Expression, form: SwiftType) -> Expression {
    Runtime::ErasedForms.value().member("same").call_with(vec![
        Argument::unlabelled(value),
        Argument {
            label: Some("as".to_owned()),
            value: Expression::Metatype(form),
        },
    ])
}
