//! The impl witness of a trait for its existential object.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::{CallerKind, RequirementCaller};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{TraitObject, Type};

use super::{object_method_name, param};
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::drops::glues::{VALUE, drops_self};
use crate::generics::own_bound;
use crate::items::inout::requirement_place;
use crate::items::objects::shape::{
    Inherited, ObjectShape, Receiver, fixing, formatted_bound, opened_object,
};
use crate::items::objects::supertrait_witness_name;
use crate::items::objects::{ERROR_WITNESS, WITNESS};
use crate::items::shims::requirement_shim;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Literal, Relation, Requirement,
    Statement, Type as SwiftType,
};
use crate::witnesses::associated::{associated_bound_member, bound_member};

/// A trait the witness conforms to for an object, and that trait's object at the types the
/// object fixes: the object's own trait, or one of its supertraits.
pub(super) struct Conformed<'shape, 'ir> {
    pub(super) shape: &'shape ObjectShape<'ir>,
    pub(super) object: TraitObject,
    pub(super) name: String,
}

impl<'ir> SwiftCodegen<'ir> {
    /// The object's witness of its own trait, generic over the types its vtable leaves open.
    pub(super) fn object_witness_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        span: Option<SpanId>,
    ) -> Option<Declaration> {
        let conformed = Conformed {
            shape,
            object: owner_opened(shape),
            name: WITNESS.to_owned(),
        };
        self.conformed_witness(shape, &conformed, span)
    }

    /// The witness of `conformed`'s trait for the object of `owner`'s trait: `Value` is the
    /// object, which a supertrait's methods are called on as they are on its own, and the
    /// witness takes the generics of the object's own witness.
    pub(super) fn conformed_witness(
        &self,
        owner: &ObjectShape<'ir>,
        conformed: &Conformed<'_, 'ir>,
        span: Option<SpanId>,
    ) -> Option<Declaration> {
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait with no place in the source");
            return None;
        };
        let shape = conformed.shape;
        let protocol = self.witness_protocol(TraitId::User(shape.symbol), place)?;
        let opened = owner_opened(owner);
        let object = self.object_type_of(&opened, span)?;
        let dynamic = Type::TraitObject(Box::new(opened.clone()));
        let trait_name = self.symbol_name(shape.symbol)?;
        let own = shape.symbol == owner.symbol;
        let mut members = vec![Declaration::TypeAlias {
            name: VALUE.to_owned(),
            ty: object,
        }];
        let bounds = if own {
            self.object_associated_bounds(owner)?
        } else {
            Vec::new()
        };
        for (index, associated) in shape.associated.iter().enumerate() {
            if own {
                members.push(Declaration::TypeAlias {
                    name: associated.name.clone(),
                    ty: SwiftType::named(&associated_generic_usize(index), &[]),
                });
                if associated.needs_drop {
                    members.push(associated_drop_implementation(
                        &associated.name,
                        SwiftType::named(&associated_drop_generic(index), &[]),
                    ));
                }
                // Each bound's impl is the one the witness is handed.
                for bound in bounds
                    .iter()
                    .filter(|bound| bound.associated == index && self.witnessed(bound.bound))
                {
                    members.push(Declaration::TypeAlias {
                        name: associated_bound_member(&associated.name, bound.position),
                        ty: SwiftType::named(&associated_bound_generic(index, bound.position), &[]),
                    });
                }
                continue;
            }
            // A supertrait's type is what the object fixes it at, dropped by the glue of that.
            let Some(fixed) = associated.fixed(&conformed.object) else {
                self.error(
                    place,
                    "rydshift: a supertrait of a trait object leaves a type open",
                );
                return None;
            };
            members.push(Declaration::TypeAlias {
                name: associated.name.clone(),
                ty: self.swift_type(fixed, span)?,
            });
            if associated.needs_drop {
                let glue = match owner_associated(owner, fixed) {
                    Some(index) => SwiftType::named(&associated_drop_generic(index), &[]),
                    None => self.drop_glue_type(fixed, place)?,
                };
                members.push(associated_drop_implementation(&associated.name, glue));
            }
        }
        // Each formatting supertrait is the object's own witness of it, and each supertrait of
        // the crate's the object's witness of that.
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let associated_arguments = || {
            (0..owner.associated.len())
                .map(|index| SwiftType::named(&associated_generic_usize(index), &[]))
                .collect::<Vec<_>>()
        };
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if let Some(formatted) = formatted_bound(bound, &shape.formats) {
                members.push(Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: SwiftType::Named {
                        path: vec![formatted.witness().to_owned()],
                        arguments: associated_arguments(),
                    },
                });
            } else if bound.trait_id == TraitId::Std(StdTrait::Error)
                && matches!(&bound.self_ty, Type::Parameter(id) if id.is_self)
            {
                // The object's own impl of `Error`, which its namespace declares.
                members.push(Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: SwiftType::Named {
                        path: vec![ERROR_WITNESS.to_owned()],
                        arguments: associated_arguments(),
                    },
                });
            } else if let Some(supertrait) = shape
                .supertraits
                .iter()
                .find(|supertrait| supertrait.trait_ref == *bound)
                && let Inherited::User(symbol) = supertrait.inherited
            {
                let Some(path) = self.context.index.path(self.context.krate, symbol) else {
                    self.error(
                        place,
                        "rydshift: a supertrait the Swift back end cannot name",
                    );
                    return None;
                };
                let (generics, _) = self.object_witness_generics(owner, place)?;
                members.push(Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: SwiftType::Named {
                        path: vec![supertrait_witness_name(&path)],
                        arguments: generics
                            .iter()
                            .map(|generic| SwiftType::named(&generic.name, &[]))
                            .collect(),
                    },
                });
            }
        }
        for method in &shape.methods {
            let (receiver, held) = match method.receiver {
                Receiver::Shared => (
                    Type::Reference {
                        mutable: false,
                        pointee: Box::new(dynamic.clone()),
                    },
                    Expression::name("param0"),
                ),
                Receiver::Mutable => (
                    Type::Reference {
                        mutable: true,
                        pointee: Box::new(dynamic.clone()),
                    },
                    Expression::name("param0").member("value"),
                ),
                Receiver::Passed => (dynamic.clone(), Expression::name("param0")),
                Receiver::Boxed => (
                    Type::Std(StdType::Box, vec![dynamic.clone()]),
                    Expression::name("param0").member("value"),
                ),
                Receiver::Counted => (
                    Type::Std(StdType::Rc, vec![dynamic.clone()]),
                    Expression::name("param0").member("value"),
                ),
            };
            let mut receiver_param = param("param0", self.swift_type(&receiver, span)?);
            receiver_param.inout = matches!(method.receiver, Receiver::Passed);
            let mut params = vec![receiver_param];
            let mut arguments = match method.receiver {
                Receiver::Counted => vec![Expression::name("param0")],
                Receiver::Shared | Receiver::Mutable | Receiver::Boxed | Receiver::Passed => {
                    Vec::new()
                }
            };
            if method.bounded {
                let declared = Declaration::Function(self.bounded_witness_method(
                    method,
                    trait_item,
                    &trait_name,
                    held,
                    arguments,
                    place,
                )?);
                members.extend(self.caller_members(
                    &declared,
                    method.method.caller,
                    CallerKind::Own,
                )?);
                members.push(declared);
                continue;
            }
            for (position, ty) in method.method.params.iter().enumerate().skip(1) {
                let name = format!("param{position}");
                let passed = requirement_place(method.method, position);
                let fixed = fixing(
                    passed.unwrap_or(ty),
                    shape.symbol,
                    &shape.associated,
                    &conformed.object,
                );
                let mut parameter = param(
                    &name,
                    if passed.is_some() {
                        self.swift_inout_type(&fixed, span)?
                    } else {
                        self.swift_type(&fixed, span)?
                    },
                );
                parameter.inout = passed.is_some();
                params.push(parameter);
                let value = Expression::Name(name);
                arguments.push(if passed.is_some() {
                    Expression::InOut(Box::new(value))
                } else {
                    value
                });
            }
            if method.method.caller == RequirementCaller::Tracked {
                params.push(param(CALLER, Runtime::Location.ty(Vec::new())));
                arguments.push(Expression::name(CALLER));
            }
            let declared = Declaration::Function(SwiftFunction {
                name: method.name.clone(),
                is_static: true,
                generics: Vec::new(),
                params,
                throws: Some(panics()),
                output: self.swift_type(
                    &fixing(
                        &method.method.output,
                        shape.symbol,
                        &shape.associated,
                        &conformed.object,
                    ),
                    span,
                )?,
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    held.member(&object_method_name(&trait_name, &method.name))
                        .call(arguments)
                        .tried(),
                ))]),
            });
            members.extend(self.caller_members(
                &declared,
                method.method.caller,
                CallerKind::Own,
            )?);
            members.push(declared);
        }
        let own_bound = own_bound(trait_item)?;
        let omitted = self.trait_scoped(trait_item, own_bound, || {
            shape
                .omitted_methods
                .iter()
                .map(|method| self.omitted_object_method(method, trait_item))
                .collect::<Option<Vec<_>>>()
        })?;
        members.extend(omitted.into_iter().flatten());
        if drops_self(trait_item) {
            members.push(self.associated_drop_function(VALUE, &dynamic, place)?);
        }
        let (generics, requirements) = self.object_witness_generics(owner, place)?;
        Some(Declaration::Witness {
            name: conformed.name.clone(),
            generics,
            conforms: vec![protocol],
            requirements,
            members,
        })
    }

    /// A method excluded from a Rust trait object's vtable still has to meet the full Swift
    /// witness protocol, its shim too where only some impl tracks it. Rust permits the object
    /// only when the method requires `Self: Sized`, so these bodies cannot be reached by a
    /// well-typed Rust program.
    fn omitted_object_method(
        &self,
        method: &'ir rydshift_ir::item::TraitMethod,
        trait_item: &'ir rydshift_ir::item::Trait,
    ) -> Option<Vec<Declaration>> {
        let requirement = self.requirement(method, trait_item)?;
        let shim = match method.caller {
            RequirementCaller::ImplTracked => requirement_shim(&requirement),
            RequirementCaller::Own | RequirementCaller::Tracked => None,
        };
        std::iter::once(requirement)
            .chain(shim)
            .map(|declared| {
                let Declaration::Function(mut function) = declared else {
                    return None;
                };
                function.body = Some(vec![Statement::Expression(
                    Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                        Literal::String(
                            "a Self: Sized method called through a trait object's witness"
                                .to_owned(),
                        ),
                    )]),
                )]);
                Some(Declaration::Function(function))
            })
            .collect()
    }
}

impl SwiftCodegen<'_> {
    /// What the witnesses of `shape`'s object are generic at: the types its vtable leaves open,
    /// the glue of each it drops, and the impl of each bound of its associated types, the type
    /// itself conforming to a protocol of Swift's.
    fn object_witness_generics(
        &self,
        shape: &ObjectShape<'_>,
        place: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>)> {
        let (mut generics, mut requirements) = witness_generics(shape);
        let opened = owner_opened(shape);
        for bound in self.object_associated_bounds(shape)? {
            let (fixed, projections) = self.fixed_object_bound(shape, &opened, &bound);
            if let Some(protocol) = self.direct_protocol(fixed.trait_id) {
                requirements.push(Requirement {
                    left: self.swift_type(&fixed.self_ty, Some(place))?,
                    relation: Relation::Conforms,
                    right: self.framework_type(protocol, Some(place))?,
                });
                continue;
            }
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
        }
        Some((generics, requirements))
    }
}

fn witness_generics(shape: &ObjectShape<'_>) -> (Vec<Generic>, Vec<Requirement>) {
    let mut generics = shape
        .associated
        .iter()
        .enumerate()
        .map(|(index, _)| Generic {
            name: associated_generic_usize(index),
            conforms: None,
        })
        .collect::<Vec<_>>();
    let mut requirements = Vec::new();
    for (index, associated) in shape.associated.iter().enumerate() {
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

fn associated_generic_usize(index: usize) -> String {
    format!("ObjectAssociated{index}")
}

/// The generic of an object's witness that is the impl of the bound at `position` of its
/// associated type at `index`.
fn associated_bound_generic(index: usize, position: usize) -> String {
    format!("ObjectAssociatedBound{index}_{position}")
}

fn associated_drop_generic(index: usize) -> String {
    format!("ObjectAssociatedDrop{index}")
}

fn associated_drop_implementation(name: &str, glue: SwiftType) -> Declaration {
    Declaration::Function(SwiftFunction {
        name: crate::witnesses::associated::associated_drop(name),
        is_static: true,
        generics: Vec::new(),
        params: vec![param("param0", SwiftType::named(name, &[]))],
        throws: Some(panics()),
        output: SwiftType::unit(),
        requirements: Vec::new(),
        body: Some(vec![Statement::Expression(
            Expression::TypeName(glue)
                .member("drop")
                .call(vec![Expression::name("param0")])
                .tried(),
        )]),
    })
}

/// The object of `owner`'s trait, its open types the generics of its witness.
pub(super) fn owner_opened(owner: &ObjectShape<'_>) -> TraitObject {
    opened_object(owner.symbol, &owner.associated, |index, _| {
        Type::Parameter(GenericParamId {
            index: 0,
            name: associated_generic_usize(index),
            is_self: false,
        })
    })
}

/// The position among `owner`'s open types of `ty`, where it is one of the generics of its witness.
fn owner_associated(owner: &ObjectShape<'_>, ty: &Type) -> Option<usize> {
    let Type::Parameter(parameter) = ty else {
        return None;
    };
    (0..owner.associated.len()).find(|index| {
        parameter.name == associated_generic_usize(*index)
            && owner
                .associated
                .get(*index)
                .is_some_and(|associated| associated.needs_drop)
    })
}
