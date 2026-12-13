//! The members of a trait object's conformer: the vtable's methods, each calling the impl's.

use super::super::callables::{callable_field, callable_requirement};
use super::super::shape::{Inherited, ObjectMethod, ObjectShape, fixing, inherited_object};
use super::support::{
    any_implementation, counted_receiver, error_held_implementation, error_implementation,
    format_implementation, receiver,
};
use super::{Conformer, format_method_name, object_method_name, param, witness_value};
use crate::SwiftCodegen;
use crate::items::names::shim_name;
use crate::items::objects::viewed::{ViewForm, viewed_requirement};
use crate::items::objects::{ERROR_HELD, ErrorMethod};
use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Expression, Function as SwiftFunction, Literal, Statement};
use rydshift_ir::item::RequirementCaller;
use std::collections::BTreeSet;

impl<'ir> SwiftCodegen<'ir> {
    /// The members `conformer` declares for the methods, formatting and supertraits of `shape`,
    /// each once: a supertrait's method `seen` already holds is met by the one declared first.
    pub(super) fn conformer_members(
        &self,
        shape: &ObjectShape<'ir>,
        conformer: &Conformer<'_>,
        seen: &mut BTreeSet<String>,
        members: &mut Vec<Declaration>,
    ) -> Option<()> {
        let Conformer {
            holder,
            witness,
            place,
            ..
        } = *conformer;
        let trait_name = self.object_trait_name(shape.symbol)?;
        for method in &shape.methods {
            let name = object_method_name(&trait_name, &method.name);
            if !seen.insert(name) {
                continue;
            }
            if method.bounded {
                let trait_item = self.context.index.trait_item(shape.symbol)?;
                members.push(Declaration::Function(self.bounded_conformer_method(
                    method,
                    trait_item,
                    &trait_name,
                    holder,
                    witness,
                    place,
                )?));
                continue;
            }
            members.push(Declaration::Function(self.conformer_method(
                shape,
                method,
                conformer,
                &trait_name,
            )?));
        }
        // The function of a function supertrait is the one the conformer was made with.
        for callable in &shape.callables {
            let function = fixing(
                &callable.function,
                shape.symbol,
                &shape.associated,
                conformer.opened,
            );
            let name = callable_requirement(&trait_name, &callable.witness);
            if !seen.insert(name.clone()) {
                continue;
            }
            members.push(Declaration::Function(SwiftFunction {
                name,
                is_static: false,
                generics: Vec::new(),
                params: Vec::new(),
                throws: None,
                output: self.swift_type(&function, Some(place))?,
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    Expression::SelfValue.member(&callable_field(&trait_name, &callable.witness)),
                ))]),
            }));
        }
        for formatted in &shape.formats {
            if !seen.insert(format_method_name(*formatted).to_owned()) {
                continue;
            }
            let inherited = self.format_witness_type(shape.symbol, *formatted, witness, place)?;
            members.push(Declaration::Function(format_implementation(
                *formatted, holder, inherited,
            )));
        }
        for supertrait in &shape.supertraits {
            let inherited_witness = witness.clone().member(&supertrait.witness, Vec::new());
            match supertrait.inherited {
                Inherited::User(symbol) => {
                    let inherited = self.object_shape_at(symbol, Some(place))?;
                    let trait_item = self.context.index.trait_item(shape.symbol)?;
                    let inherited_opened = inherited_object(
                        shape,
                        conformer.opened,
                        &inherited,
                        &supertrait.trait_ref,
                        &trait_item.generics.projections,
                        self.context
                            .index
                            .trait_item(symbol)
                            .map_or(&[][..], |inherited_trait| {
                                &inherited_trait.generics.projections
                            }),
                    );
                    let inherited_conformer = Conformer {
                        holder,
                        witness: &inherited_witness,
                        opened: &inherited_opened,
                        place,
                        implied: conformer.implied,
                    };
                    self.within_supertrait(&inherited, &inherited_opened, place, || {
                        self.conformer_members(&inherited, &inherited_conformer, seen, members)
                    })??;
                }
                Inherited::Any if seen.insert("dynAny".to_owned()) => {
                    members.push(Declaration::Function(any_implementation(
                        holder,
                        inherited_witness,
                    )));
                }
                Inherited::Any => {}
                // The conformer's iterator is the iterator source's (`iterator_members`), and a
                // held supertrait has nothing the conformer gives (`holding.rs`).
                Inherited::Iterator | Inherited::Held => {}
                Inherited::Viewed(symbol) => {
                    let trait_name = self.object_trait_name(shape.symbol)?;
                    if seen.insert(viewed_requirement(&trait_name, &supertrait.witness)) {
                        members.push(Declaration::Function(self.viewed_user_implementation(
                            shape,
                            supertrait,
                            symbol,
                            conformer,
                            inherited_witness,
                        )?));
                    }
                }
                Inherited::Error => {
                    for method in ErrorMethod::ALL {
                        if seen.insert(method.requirement().to_owned()) {
                            members.push(Declaration::Function(error_implementation(
                                method,
                                holder,
                                inherited_witness.clone(),
                            )));
                        }
                    }
                    if seen.insert(ERROR_HELD.to_owned()) {
                        members.push(Declaration::Function(error_held_implementation(
                            holder,
                            inherited_witness,
                        )));
                    }
                }
                Inherited::Standard(standard) => {
                    let trait_name = self.object_trait_name(shape.symbol)?;
                    if !seen.insert(viewed_requirement(&trait_name, &supertrait.witness)) {
                        continue;
                    }
                    for form in [ViewForm::Fixed, ViewForm::Erased] {
                        members.extend(
                            self.viewed_implementation(
                                shape,
                                supertrait,
                                standard,
                                conformer,
                                inherited_witness.clone(),
                                form,
                            )?
                            .map(Declaration::Function),
                        );
                    }
                }
            }
        }
        Some(())
    }

    pub(super) fn conformer_method(
        &self,
        shape: &ObjectShape<'ir>,
        method: &ObjectMethod<'_>,
        conformer: &Conformer<'_>,
        trait_name: &str,
    ) -> Option<SwiftFunction> {
        let Conformer {
            holder,
            witness,
            opened,
            place,
            ..
        } = *conformer;
        let signature = self.vtable_signature(method, shape, opened, Some(place))?;
        let (generics, mut params) = counted_receiver(method.receiver);
        let mut arguments = Vec::new();
        for (index, (ty, inout)) in signature.params.into_iter().enumerate() {
            let name = format!("param{index}");
            let mut parameter = param(&name, ty);
            parameter.inout = inout;
            params.push(parameter);
            let value = Expression::name(&name);
            arguments.push(if inout {
                Expression::InOut(Box::new(value))
            } else {
                value
            });
        }
        let receiver = receiver(holder, method.receiver, witness_value(witness));
        let body = match receiver {
            Some(receiver) => {
                arguments.insert(0, receiver);
                let called = match method.method.caller {
                    RequirementCaller::ImplTracked => shim_name(&method.name),
                    RequirementCaller::Own | RequirementCaller::Tracked => method.name.clone(),
                };
                vec![Statement::Return(Some(
                    Expression::TypeName(witness.clone())
                        .member(&called)
                        .call(arguments)
                        .tried(),
                ))]
            }
            // Rust calls no method through an object that cannot hand it its receiver: one that
            // takes it mutably through a shared object, or a box through one not made of a box.
            None => vec![Statement::Expression(
                Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                    Literal::String(
                        "a method called through a trait object that cannot hand it its receiver"
                            .to_owned(),
                    ),
                )]),
            )],
        };
        Some(SwiftFunction {
            name: object_method_name(trait_name, &method.name),
            is_static: false,
            generics,
            params,
            throws: Some(panics()),
            output: signature.output,
            requirements: Vec::new(),
            body: Some(body),
        })
    }
}
