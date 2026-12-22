//! The impl witness of a trait for its existential object.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::{CallerKind, RequirementCaller};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, TraitObject, Ty, Type, Tys};

pub(super) mod generics;
mod omitted;
mod reached;

use self::generics::{
    associated_bound_drop_generic, associated_bound_generic, associated_drop_generic,
    associated_drop_implementation, dropping_implementation, owner_associated, owner_member,
    owner_member_index, owner_opened, same_form,
};
use super::{object_method_name, param};
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::drops::glues::{VALUE, drops_self};
use crate::drops::projected::defaults::{given_name, self_projections};
use crate::generics::own_bound;
use crate::items::inout::requirement_place;
use crate::items::objects::holding::made_generic;
use crate::items::objects::shape::{
    Inherited, ObjectMember, ObjectShape, Receiver, formatted_bound,
};
use crate::items::objects::viewed::ViewForm;
use crate::items::objects::vtable_witness::iterating_object;
use crate::items::objects::{ERROR_WITNESS, ITERATOR_VIEW, WITNESS};
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Statement, Type as SwiftType,
};
use crate::witnesses::associated::{associated_bound_member, bound_member};

/// A trait the witness conforms to for an object, and that trait's object at the types the
/// object fixes: the object's own trait, or one of its supertraits.
pub(super) struct Conformed<'shape, 'ir> {
    pub(super) shape: &'shape ObjectShape<'ir>,
    pub(super) object: TraitObject,
    pub(super) name: String,
    /// The requirement of each object on the way from the owner's that views the value as the
    /// next, which the witness calls the trait's methods through.
    pub(super) route: Vec<String>,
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
            route: Vec::new(),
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
        let trait_name = self.object_trait_name(shape.symbol)?;
        let own = shape.symbol == owner.symbol;
        let owner_erased = self.owner_erased_members(owner, span)?;
        let mut members = vec![Declaration::TypeAlias {
            name: VALUE.to_owned(),
            ty: object,
        }];
        let bounds = if own {
            self.object_associated_bounds(owner)?
        } else {
            Vec::new()
        };
        // The glue of each type of the object's it drops, which what a bound on `Self` gives
        // is dropped by too.
        let mut glues = Vec::new();
        for (index, associated) in shape.associated.iter().enumerate() {
            if own {
                let member = owner_member(owner, index);
                // A parameter the trait erases is what its protocol writes.
                let ty = match &associated.id {
                    ObjectMember::Parameter(_, parameter)
                        if self.erased_trait_parameters(shape).contains(parameter) =>
                    {
                        self.in_trait_scope(shape, || {
                            self.swift_type(&Type::Parameter(parameter.clone()), span)
                        })?
                    }
                    ObjectMember::Parameter(..) | ObjectMember::Associated(_) => {
                        self.swift_type(&member, span)?
                    }
                    // What the witness of the bound it is of gives.
                    ObjectMember::BoundItem(_) => {
                        let Some((held, members)) = associated.witness_path.split_first() else {
                            self.error(
                                place,
                                "rydshift: an associated type of a bound a trait object's method names, without its bound's witness",
                            );
                            return None;
                        };
                        members
                            .iter()
                            .fold(SwiftType::named(held, &[]), |ty, member| {
                                ty.member(member, Vec::new())
                            })
                    }
                };
                members.push(Declaration::TypeAlias {
                    name: associated.name.clone(),
                    ty,
                });
                if associated.needs_drop {
                    let glue = match (&associated.bound, owner_associated(owner, &member)) {
                        (None, _) => SwiftType::named(&associated_drop_generic(index), &[]),
                        (Some(_), Some(open)) => {
                            SwiftType::named(&associated_drop_generic(open), &[])
                        }
                        (Some(_), None) => self.drop_glue_type(&member, place)?,
                    };
                    glues.push((associated.id.clone(), glue.clone()));
                    members.push(associated_drop_implementation(&associated.name, glue));
                }
                // Each bound's impl is the one the witness is handed.
                for bound in bounds
                    .iter()
                    .filter(|bound| bound.associated == index && self.witnessed(bound.bound))
                {
                    let member = associated_bound_member(&associated.name, bound.position);
                    members.push(Declaration::TypeAlias {
                        name: member.clone(),
                        ty: SwiftType::named(&associated_bound_generic(index, bound.position), &[]),
                    });
                    // What the bound gives, dropped by the glue the witness is handed of it.
                    let drops = self.object_bound_drops(
                        owner,
                        bound,
                        &SwiftType::named(&member, &[]),
                        place,
                    )?;
                    for (given, dropped) in drops.into_iter().enumerate() {
                        let glue = associated_bound_drop_generic(index, bound.position, given);
                        members.push(dropping_implementation(
                            &dropped.name,
                            dropped.value,
                            Some(SwiftType::named(&glue, &[])),
                        ));
                    }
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
            // One the owner's trait takes as a parameter it erases is what the owner's protocol
            // writes, as its bound by this supertrait requires.
            let erased = owner_member_index(owner, &fixed)
                .and_then(|index| owner.associated.get(index))
                .and_then(|member| match &member.id {
                    ObjectMember::Parameter(_, parameter)
                        if self.erased_trait_parameters(owner).contains(parameter) =>
                    {
                        Some(parameter.clone())
                    }
                    ObjectMember::Parameter(..)
                    | ObjectMember::Associated(_)
                    | ObjectMember::BoundItem(_) => None,
                });
            let ty = match erased {
                Some(parameter) => self
                    .in_trait_scope(owner, || self.swift_type(&Type::Parameter(parameter), span))?,
                None => self.swift_type(&fixed, span)?,
            };
            members.push(Declaration::TypeAlias {
                name: associated.name.clone(),
                ty,
            });
            if associated.needs_drop {
                let glue = match owner_associated(owner, &fixed) {
                    Some(index) => SwiftType::named(&associated_drop_generic(index), &[]),
                    None => self.drop_glue_type(&fixed, place)?,
                };
                glues.push((associated.id.clone(), glue.clone()));
                members.push(associated_drop_implementation(&associated.name, glue));
            }
        }
        // Each formatting supertrait is the object's own witness of it, and each supertrait of
        // the crate's the object's witness of that.
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let associated_arguments = (0..owner.associated.len())
            .map(|index| self.swift_type(&owner_member(owner, index), span))
            .collect::<Option<Vec<_>>>()?;
        let parameters = self.parameter_bounds(owner, place)?;
        if !conformed.route.is_empty()
            && shape
                .methods
                .iter()
                .any(|method| matches!(method.receiver, Receiver::Counted))
        {
            return self.unsupported(
                Some(place),
                "a method taking `self: Rc<Self>` of a supertrait a trait object views its value as, beside one of the same trait at other arguments",
            );
        }
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if let Some(formatted) = formatted_bound(bound, &shape.formats) {
                members.push(Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: SwiftType::Named {
                        path: vec![formatted.witness().to_owned()],
                        arguments: associated_arguments.clone(),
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
                        arguments: associated_arguments.clone(),
                    },
                });
            } else if shape.supertraits.iter().any(|supertrait| {
                matches!(supertrait.inherited, Inherited::Iterator)
                    && supertrait.trait_ref == *bound
            }) && let TraitId::Std(asked) = bound.trait_id
            {
                // The runtime's impl of `Iterator` of the object, through the view of it the
                // namespace declares, its items at the form the trait's protocol writes where it
                // fixes them at a parameter it erases.
                let mut view = SwiftType::Named {
                    path: vec![ITERATOR_VIEW.to_owned()],
                    arguments: associated_arguments.clone(),
                };
                if let Some(form) = self.erased_items(shape, trait_item, span)? {
                    view = Runtime::FormedItemsView.ty(vec![view, form]);
                }
                members.push(Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: Runtime::Viewed(iterating_object(asked)).ty(vec![view]),
                });
            } else if let Some(supertrait) = shape
                .supertraits
                .iter()
                .find(|supertrait| supertrait.trait_ref == *bound)
                && let Inherited::Standard(_) = supertrait.inherited
                && let TraitId::Std(asked) = bound.trait_id
            {
                // The runtime's impl of the supertrait, through the namespace's view of the
                // object as the runtime's object of it, as the trait's protocol writes it.
                let reached = self.reached_standards(owner, &opened, place)?;
                let Some(entry) = reached.iter().find(|entry| {
                    entry.declaring == shape.symbol && entry.witness == supertrait.witness
                }) else {
                    self.error(place, "rydshift: a supertrait a trait object does not hold");
                    return None;
                };
                // A `BuildHasher` makes its hasher at the impl the witness is generic at.
                let hashing = (asked == StdTrait::BuildHasher).then(|| {
                    SwiftType::named(&made_generic(&trait_name, &supertrait.witness), &[])
                });
                let view = SwiftType::Named {
                    path: vec![entry.view(ViewForm::Erased)],
                    arguments: associated_arguments.clone(),
                };
                members.push(Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: self.viewed_witness(
                        entry,
                        asked,
                        (view, ViewForm::Erased),
                        hashing,
                        place,
                    )?,
                });
            } else if let Some(supertrait) = shape
                .supertraits
                .iter()
                .find(|supertrait| supertrait.trait_ref == *bound)
                && let Inherited::Held = supertrait.inherited
                && let TraitId::Std(asked) = bound.trait_id
            {
                // The runtime's impl of the supertrait, never called, of the object; of an
                // `IntoIterator`, at the impl of `Iterator` the witness is generic at.
                let types = self.held_types(shape, supertrait, &conformed.object)?;
                let iterated = (asked == StdTrait::IntoIterator).then(|| {
                    SwiftType::named(&made_generic(&trait_name, &supertrait.witness), &[])
                });
                members.push(Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: self.holding_witness(
                        asked,
                        SwiftType::named(VALUE, &[]),
                        &types,
                        iterated,
                        place,
                    )?,
                });
            } else {
                members.extend(self.reached_bound_member(
                    owner,
                    conformed,
                    (position, bound),
                    &parameters,
                    place,
                )?);
            }
        }
        for method in &shape.methods {
            let (receiver, held) = match method.receiver {
                Receiver::Shared => (
                    Type::Reference {
                        mutable: false,
                        pointee: Ty::new(dynamic.clone()),
                    },
                    Expression::name("param0"),
                ),
                Receiver::Mutable => (
                    Type::Reference {
                        mutable: true,
                        pointee: Ty::new(dynamic.clone()),
                    },
                    Expression::name("param0").member("value"),
                ),
                // The object a kept receiver is handed the `MutRef` of is the object itself,
                // which says where its value lies.
                Receiver::Kept => (
                    Type::Reference {
                        mutable: true,
                        pointee: Ty::new(dynamic.clone()),
                    },
                    Expression::name("param0").member("value"),
                ),
                Receiver::Passed => (dynamic.clone(), Expression::name("param0")),
                Receiver::Boxed => (
                    Type::Std(StdType::Box, Tys::new(vec![dynamic.clone()])),
                    Expression::name("param0").member("value"),
                ),
                Receiver::Counted => (
                    Type::Std(StdType::Rc, Tys::new(vec![dynamic.clone()])),
                    Expression::name("param0").member("value"),
                ),
            };
            let held = conformed
                .route
                .iter()
                .fold(held, |reached, view| reached.member(view).call(Vec::new()));
            let mut receiver_param = param("param0", self.swift_type(&receiver, span)?);
            receiver_param.inout = matches!(method.receiver, Receiver::Passed);
            let mut params = vec![receiver_param];
            let mut arguments = match method.receiver {
                Receiver::Counted => vec![Expression::name("param0")],
                Receiver::Shared
                | Receiver::Kept
                | Receiver::Mutable
                | Receiver::Boxed
                | Receiver::Passed => Vec::new(),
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
                // A parameter the trait erases is what its protocol writes, as the object's
                // protocol and its conformers write it.
                let written = self.object_member_type(
                    shape,
                    passed.unwrap_or(ty),
                    &conformed.object,
                    passed.is_some(),
                    span,
                )?;
                let erased = written.substituted(&owner_erased);
                let mut parameter = param(&name, erased.clone());
                parameter.inout = passed.is_some();
                params.push(parameter);
                let value = Expression::Name(name);
                arguments.push(if passed.is_some() {
                    Expression::InOut(Box::new(value))
                } else if erased == written {
                    value
                } else {
                    same_form(value, written)
                });
            }
            if method.method.caller == RequirementCaller::Tracked {
                params.push(param(CALLER, Runtime::Location.ty(Vec::new())));
                arguments.push(Expression::name(CALLER));
            }
            // What the object gives at its own form is what the owner's protocol writes, which
            // the object's form is wherever generic code holds it by the owner's trait.
            let output = self.object_member_type(
                shape,
                &method.method.output,
                &conformed.object,
                false,
                span,
            )?;
            let called = held
                .member(&object_method_name(&trait_name, &method.name))
                .call(arguments)
                .tried();
            let given = if output.substituted(&owner_erased) == output {
                called
            } else {
                same_form(called, output.substituted(&owner_erased))
            };
            let declared = Declaration::Function(SwiftFunction {
                name: method.name.clone(),
                is_static: true,
                generics: Vec::new(),
                params,
                throws: Some(panics()),
                output: output.substituted(&owner_erased),
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(given))]),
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
        // What a bound on `Self` gives, as an iterator's item of a trait that extends
        // `Iterator`, which the protocol's defaults drop: the object's type of it.
        for (position, _, given) in self_projections(trait_item) {
            let dropped =
                SwiftType::named(&bound_member(position), &[]).member(given.as_str(), Vec::new());
            let name = given_name(position, given);
            let glue = glues.iter().find_map(|(id, glue)| {
                (*id == ObjectMember::Associated(AssociatedTypeId::Std(given))).then_some(glue)
            });
            // A type the object holds no glue of drops nothing.
            members.push(dropping_implementation(&name, dropped, glue.cloned()));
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
}
