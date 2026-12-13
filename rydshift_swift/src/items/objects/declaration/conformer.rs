//! The conformer of a trait object's protocol for each holder, boxed, placed or lent: a struct
//! generic at the witness of the impl it calls, which stores the value, its glue, its layout and
//! the functions of its function supertraits.

use std::collections::BTreeSet;

use rydshift_ir::call::TraitId;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::super::IDENTITY_FIELD;
use super::super::layout::{LAYOUT, LAYOUT_FIELD, layout_implementation};
use super::super::shape::{Inherited, ObjectMember, ObjectShape};
use super::super::standard_kinds::Standard;
use super::super::viewed::ReachedStandard;
use super::placed::{placed_members, unplaced_assignment};
use super::support::{drop_implementation, glue_type};
use super::witness::generics::owner_opened;
use super::{Conformer, GLUE, Holder, VALUE_FIELD, param, witness_value};
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{
    Declaration, Expression, Generic, Relation, Requirement, Statement, Type as SwiftType,
};

impl<'ir> SwiftCodegen<'ir> {
    pub(super) fn object_conformer(
        &self,
        shape: &ObjectShape<'ir>,
        holder: Holder,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<Declaration> {
        let mut witness_name = "ObjectImplWitness".to_owned();
        while shape
            .associated
            .iter()
            .any(|associated| associated.name == witness_name)
        {
            witness_name.insert_str(0, "Object");
        }
        let witness = SwiftType::named(&witness_name, &[]);
        let value = witness_value(&witness);
        let stored = match holder {
            Holder::Boxed => Runtime::Box.ty(vec![value.clone()]),
            Holder::Placed => Runtime::MutRef.ty(vec![value.clone()]),
            Holder::Lent => value,
        };
        let mut members = vec![
            Declaration::Stored {
                name: VALUE_FIELD.to_owned(),
                ty: stored.clone(),
            },
            Declaration::Stored {
                name: GLUE.to_owned(),
                ty: glue_type(),
            },
            Declaration::Stored {
                name: LAYOUT_FIELD.to_owned(),
                ty: Runtime::Layout(LayoutName::RustLayout).ty(Vec::new()),
            },
            Declaration::Initializer {
                params: vec![
                    param(VALUE_FIELD, stored),
                    param(
                        LAYOUT,
                        Runtime::Layout(LayoutName::RustLayout).ty(Vec::new()),
                    ),
                    param(GLUE, glue_type()),
                ],
                body: vec![
                    Statement::Assign {
                        target: Expression::SelfValue.member(VALUE_FIELD),
                        value: Expression::name(VALUE_FIELD),
                    },
                    Statement::Assign {
                        target: Expression::SelfValue.member(LAYOUT_FIELD),
                        value: Expression::name(LAYOUT),
                    },
                    Statement::Assign {
                        target: Expression::SelfValue.member(GLUE),
                        value: Expression::name(GLUE),
                    },
                ],
            },
        ];
        // Only a `dyn Error` made of the object reads the identity of its value's type, which
        // generic code that makes no such object may have no way to know.
        if self.object_holds_error(shape) {
            members.push(Declaration::Stored {
                name: IDENTITY_FIELD.to_owned(),
                ty: Runtime::TypeId.ty(Vec::new()),
            });
            for member in &mut members {
                if let Declaration::Initializer { params, body } = member {
                    params.push(param(IDENTITY_FIELD, Runtime::TypeId.ty(Vec::new())));
                    body.push(Statement::Assign {
                        target: Expression::SelfValue.member(IDENTITY_FIELD),
                        value: Expression::name(IDENTITY_FIELD),
                    });
                }
            }
        }
        // The function of each function supertrait, which the object is made with.
        for callable in self.reached_callables(shape, opened, place)? {
            let ty = self.swift_type(&callable.function, Some(place))?;
            members.push(Declaration::Stored {
                name: callable.field(),
                ty: ty.clone(),
            });
            for member in &mut members {
                if let Declaration::Initializer { params, body } = member {
                    params.push(param(&callable.field(), ty.clone()));
                    body.push(Statement::Assign {
                        target: Expression::SelfValue.member(&callable.field()),
                        value: Expression::name(&callable.field()),
                    });
                }
            }
        }
        // A parameter the trait takes as a function is what its protocol writes, which the impl's
        // bounds give of it whatever the impl fixes it at.
        let erased_parameters = self.erased_trait_parameters(shape);
        for associated in &shape.associated {
            let ty = match &associated.id {
                ObjectMember::Parameter(_, parameter) if erased_parameters.contains(parameter) => {
                    self.in_trait_scope(shape, || {
                        self.swift_type(&Type::Parameter(parameter.clone()), Some(place))
                    })?
                }
                ObjectMember::Parameter(..)
                | ObjectMember::Associated(_)
                | ObjectMember::BoundItem(_) => associated
                    .witness_path
                    .iter()
                    .fold(witness.clone(), |ty, member| ty.member(member, Vec::new())),
            };
            members.push(Declaration::TypeAlias {
                name: associated.name.clone(),
                ty,
            });
        }
        // Each supertrait of the crate's is the impl's witness of it, which a type the trait
        // writes of it names, and what its object's protocol declares of its own is the
        // witness's too.
        for supertrait in &shape.supertraits {
            if let Inherited::User(_) = supertrait.inherited {
                members.push(Declaration::TypeAlias {
                    name: supertrait.witness.clone(),
                    ty: witness.clone().member(&supertrait.witness, Vec::new()),
                });
            }
        }
        let mut declared: Vec<String> = shape
            .associated
            .iter()
            .map(|associated| associated.name.clone())
            .collect();
        let member_bounds = self.object_member_bounds(shape, opened)?;
        let aliases = Self::member_bound_aliases(&member_bounds, &witness)
            .into_iter()
            .chain(self.supertrait_aliases(shape, &witness, place)?);
        for alias in aliases {
            if let Declaration::TypeAlias { name, .. } = &alias
                && !declared.contains(name)
            {
                declared.push(name.clone());
                members.push(alias);
            }
        }
        let implied: Vec<ReachedStandard> = self
            .reached_standards(shape, opened, place)?
            .into_iter()
            .filter(|reached| reached.standard == Standard::PartialOrd)
            .collect();
        let mut generics = vec![Generic {
            name: witness_name.clone(),
            conforms: Some(self.witness_protocol(TraitId::User(shape.symbol), place)?),
        }];
        let mut requirements: Vec<Requirement> = self
            .exact_iterator_requirement(shape, &witness)
            .into_iter()
            .collect();
        for reached in &implied {
            let equality = SwiftType::named(&reached.implied_equality(), &[]);
            generics.push(Generic {
                name: reached.implied_equality(),
                conforms: Some(Runtime::PartialEqWitness.ty(Vec::new())),
            });
            requirements.push(Requirement {
                left: equality.clone().member(VALUE, Vec::new()),
                relation: Relation::Same,
                right: witness_value(&witness),
            });
            let Some(other) = reached.object.types().next() else {
                self.error(
                    place,
                    "rydshift: a view's trait object without what it views as",
                );
                return None;
            };
            requirements.push(Requirement {
                left: equality.member("Other", Vec::new()),
                relation: Relation::Same,
                right: self.swift_type(other, Some(place))?,
            });
        }
        let conformer = Conformer {
            holder,
            witness: &witness,
            opened,
            place,
            implied: &implied,
        };
        self.conformer_members(shape, &conformer, &mut BTreeSet::new(), &mut members)?;
        self.iterator_members(shape, holder, &witness, &mut members)?;
        members.push(Declaration::Function(drop_implementation()));
        members.push(Declaration::Function(layout_implementation()));
        members.extend(placed_members(holder, &witness));
        if !matches!(holder, Holder::Boxed) {
            for member in &mut members {
                if let Declaration::Initializer { body, .. } = member {
                    body.push(unplaced_assignment());
                }
            }
        }
        let (_, protocol_name) = self.object_protocol_name(shape.symbol, Some(place))?;
        let name = match holder {
            Holder::Boxed => "Boxed",
            Holder::Placed => "Placed",
            Holder::Lent => "Lent",
        };
        Some(Declaration::GenericStruct {
            name: name.to_owned(),
            generics,
            conforms: vec![SwiftType::named(&protocol_name, &[])],
            requirements,
            members,
        })
    }

    /// The associated types the protocols `shape`'s refines declare, each what the witness of that
    /// supertrait, which `witness` of `shape`'s own trait names, gives.
    fn supertrait_aliases(
        &self,
        shape: &ObjectShape<'ir>,
        witness: &SwiftType,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut aliases = Vec::new();
        for supertrait in &shape.supertraits {
            let Inherited::User(symbol) = supertrait.inherited else {
                continue;
            };
            let inherited = witness.clone().member(&supertrait.witness, Vec::new());
            let inherited_shape = self.object_shape_at(symbol, Some(place))?;
            let bounds =
                self.object_member_bounds(&inherited_shape, &owner_opened(&inherited_shape))?;
            aliases.extend(Self::member_bound_aliases(&bounds, &inherited));
            for associated in &inherited_shape.associated {
                aliases.push(Declaration::TypeAlias {
                    name: associated.name.clone(),
                    ty: associated
                        .witness_path
                        .iter()
                        .fold(inherited.clone(), |ty, member| {
                            ty.member(member, Vec::new())
                        }),
                });
            }
            aliases.extend(self.supertrait_aliases(&inherited_shape, &inherited, place)?);
        }
        Some(aliases)
    }
}
