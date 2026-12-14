//! The protocol of a trait object: what it inherits of its supertraits of the crate's, and a
//! requirement for each method of the vtable, each formatting, callable and view of a supertrait
//! of the standard library's, each iterator it makes, its drop and its layout.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::TraitObject;

use super::super::callables::callable_requirement;
use super::super::layout::layout_requirement;
use super::super::shape::{
    Inherited, ItemNamed, ObjectMember, ObjectShape, fixing, inherited_object,
};
use super::super::viewed::ViewForm;
use super::iterator;
use super::support::{
    ObjectIterator, any_requirement, counted_receiver, drop_requirement, error_requirements,
    format_requirement, iterator_requirement,
};
use super::{object_method_name, param};
use crate::SwiftCodegen;
use crate::runtime::thrown::panics;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{
    Declaration, Function as SwiftFunction, Relation, Requirement, Type as SwiftType,
};

impl<'ir> SwiftCodegen<'ir> {
    pub(super) fn object_protocol_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        name: String,
        trait_name: &str,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<Declaration> {
        let mut conforms = Vec::new();
        let mut requirements = Vec::new();
        for supertrait in &shape.supertraits {
            if let Inherited::User(symbol) = supertrait.inherited {
                let inherited_shape = self.object_shape_at(symbol, Some(place))?;
                let trait_item = self.context.index.trait_item(shape.symbol)?;
                let inherited_object = inherited_object(
                    shape,
                    opened,
                    &inherited_shape,
                    &supertrait.trait_ref,
                    &trait_item.generics.projections,
                    self.context
                        .index
                        .trait_item(symbol)
                        .map_or(&[][..], |inherited_trait| {
                            &inherited_trait.generics.projections
                        }),
                );
                let (mut path, protocol) = self.object_protocol_name(symbol, Some(place))?;
                path.push(protocol);
                // A protocol's inheritance names none of its own associated types: what the
                // refined protocol's are is its `where` clause, and one of the same name is the
                // same associated type already.
                let arguments =
                    self.object_arguments(&inherited_shape, &inherited_object, Some(place))?;
                for (associated, argument) in inherited_shape.associated.iter().zip(arguments) {
                    let named = SwiftType::named(&associated.name, &[]);
                    // One the protocol declares again is the object's to fix, what the trait binds
                    // among them: Swift's runtime misreads an existential that fixes a primary
                    // associated type its protocol pins.
                    if let Some(own) = shape.associated.iter().find(|own| {
                        matches!(own.id, ObjectMember::Associated(_)) && own.id == associated.id
                    }) {
                        if own.name != associated.name {
                            requirements.push(Requirement {
                                left: named,
                                relation: Relation::Same,
                                right: SwiftType::named(&own.name, &[]),
                            });
                        }
                        continue;
                    }
                    if argument != named {
                        requirements.push(Requirement {
                            left: named,
                            relation: Relation::Same,
                            right: argument,
                        });
                    }
                }
                conforms.push(SwiftType::Named {
                    path,
                    arguments: Vec::new(),
                });
            }
        }
        let mut members = shape
            .associated
            .iter()
            .map(|associated| Declaration::AssociatedType {
                name: associated.name.clone(),
                conforms: None,
                default: None,
                requirements: Vec::new(),
            })
            .collect::<Vec<_>>();
        // An associated type of a bound a method names is what the bound's witness gives.
        for associated in &shape.associated {
            if let ObjectMember::BoundItem(item) = &associated.id
                && let ItemNamed::Own { path, .. } = &item.named
                && let Some((witness, members)) = path.split_first()
            {
                requirements.push(Requirement {
                    left: members
                        .iter()
                        .fold(SwiftType::named(witness, &[]), |ty, member| {
                            ty.member(member, Vec::new())
                        }),
                    relation: Relation::Same,
                    right: SwiftType::named(&associated.name, &[]),
                });
            }
        }
        let member_bounds = self.object_member_bounds(shape, opened)?;
        members.extend(self.member_bound_declarations(&member_bounds, place)?);
        for method in &shape.methods {
            if method.bounded {
                let trait_item = self.context.index.trait_item(shape.symbol)?;
                members.push(Declaration::Function(
                    self.bounded_object_requirement(method, trait_item, trait_name, place)?,
                ));
                continue;
            }
            let signature = self.vtable_signature(method, shape, opened, Some(place))?;
            let (generics, mut params) = counted_receiver(method.receiver);
            params.extend(
                signature
                    .params
                    .into_iter()
                    .enumerate()
                    .map(|(index, (ty, inout))| {
                        let mut parameter = param(&format!("param{index}"), ty);
                        parameter.inout = inout;
                        parameter
                    }),
            );
            let requirement = SwiftFunction {
                name: object_method_name(trait_name, &method.name),
                is_static: false,
                generics,
                params,
                throws: Some(panics()),
                output: signature.output,
                requirements: Vec::new(),
                body: None,
            };
            // Every holder reaches what it holds through a reference, so no requirement
            // changes the holder itself.
            members.push(Declaration::Function(requirement));
        }
        for formatted in &shape.formats {
            members.push(Declaration::Function(format_requirement(*formatted)));
        }
        if shape
            .supertraits
            .iter()
            .any(|supertrait| matches!(supertrait.inherited, Inherited::Any))
        {
            members.push(Declaration::Function(any_requirement()));
        }
        if shape
            .supertraits
            .iter()
            .any(|supertrait| matches!(supertrait.inherited, Inherited::Error))
        {
            members.extend(error_requirements().map(Declaration::Function));
        }
        for callable in &shape.callables {
            let function = fixing(&callable.function, &shape.associated, opened);
            members.push(Declaration::Function(SwiftFunction {
                name: callable_requirement(trait_name, &callable.witness),
                is_static: false,
                generics: Vec::new(),
                params: Vec::new(),
                throws: None,
                output: self.swift_type(&function, Some(place))?,
                requirements: Vec::new(),
                body: None,
            }));
        }
        for supertrait in &shape.supertraits {
            if let Inherited::Viewed(symbol) = supertrait.inherited {
                members.push(Declaration::Function(
                    self.viewed_user_requirement(shape, supertrait, symbol, opened, place)?,
                ));
            }
            if let Inherited::Standard(standard) = supertrait.inherited {
                for form in [ViewForm::Fixed, ViewForm::Erased] {
                    members.extend(
                        self.viewed_requirement_declaration(
                            shape, supertrait, standard, opened, form, place,
                        )?
                        .map(Declaration::Function),
                    );
                }
            }
        }
        if let Some(item) = iterator::item(shape) {
            for made_iterator in ObjectIterator::ALL {
                members.push(Declaration::Function(iterator_requirement(
                    made_iterator.member(),
                    &item.name,
                )));
            }
        }
        members.push(Declaration::Function(drop_requirement()));
        members.push(Declaration::Function(layout_requirement()));
        conforms.push(Runtime::Layout(LayoutName::DynamicLayout).ty(Vec::new()));
        Some(Declaration::Protocol {
            name,
            primary_associated: shape
                .associated
                .iter()
                .map(|associated| associated.name.clone())
                .collect(),
            conforms,
            requirements,
            members,
        })
    }
}
