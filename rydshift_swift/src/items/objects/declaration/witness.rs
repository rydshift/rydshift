//! The impl witness of a trait for its existential object.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::{CallerKind, RequirementCaller};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{object_method_name, param};
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::drops::glues::{VALUE, drops_self};
use crate::generics::own_bound;
use crate::items::inout::requirement_place;
use crate::items::objects::WITNESS;
use crate::items::objects::shape::{ObjectShape, Receiver, fixing, formatted_bound, opened_object};
use crate::items::shims::requirement_shim;
use crate::runtime::{Runtime, panics};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Literal, Relation, Requirement,
    Statement, Type as SwiftType,
};
use crate::witnesses::associated::bound_member;

impl<'ir> SwiftCodegen<'ir> {
    pub(super) fn object_witness_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        span: Option<SpanId>,
    ) -> Option<Declaration> {
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait with no place in the source");
            return None;
        };
        let protocol = self.witness_protocol(TraitId::User(shape.symbol), place)?;
        let opened = opened_object(shape.symbol, &shape.associated, |index, _| {
            Type::Parameter(GenericParamId {
                index: 0,
                name: associated_generic_usize(index),
                is_self: false,
            })
        });
        let object = self.object_type_of(&opened, span)?;
        let dynamic = Type::TraitObject(Box::new(opened.clone()));
        let trait_name = self.symbol_name(shape.symbol)?;
        let mut members = vec![Declaration::TypeAlias {
            name: VALUE.to_owned(),
            ty: object,
        }];
        for (index, associated) in shape.associated.iter().enumerate() {
            members.push(Declaration::TypeAlias {
                name: associated.name.clone(),
                ty: SwiftType::named(&associated_generic_usize(index), &[]),
            });
            if associated.needs_drop {
                members.push(associated_drop_implementation(
                    &associated.name,
                    &associated_drop_generic(index),
                ));
            }
        }
        // Each formatting supertrait is the object's own witness of it.
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if let Some(formatted) = formatted_bound(bound, &shape.formats) {
                members.push(Declaration::TypeAlias {
                    name: bound_member(position),
                    ty: SwiftType::Named {
                        path: vec![formatted.witness().to_owned()],
                        arguments: (0..shape.associated.len())
                            .map(|index| SwiftType::named(&associated_generic_usize(index), &[]))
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
            for (position, ty) in method.method.params.iter().enumerate().skip(1) {
                let name = format!("param{position}");
                let passed = requirement_place(method.method, position);
                let fixed = fixing(
                    passed.unwrap_or(ty),
                    shape.symbol,
                    &shape.associated,
                    &opened,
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
                        &opened,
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
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        let own = own_bound(trait_item)?;
        let omitted = self.trait_scoped(trait_item, own, || {
            shape
                .omitted_methods
                .iter()
                .map(|method| self.omitted_object_method(method, trait_item))
                .collect::<Option<Vec<_>>>()
        })?;
        members.extend(omitted.into_iter().flatten());
        if self
            .context
            .index
            .trait_item(shape.symbol)
            .is_some_and(drops_self)
        {
            members.push(self.associated_drop_function(VALUE, &dynamic, place)?);
        }
        let (generics, requirements) = witness_generics(shape);
        Some(Declaration::Witness {
            name: WITNESS.to_owned(),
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

fn associated_drop_generic(index: usize) -> String {
    format!("ObjectAssociatedDrop{index}")
}

fn associated_drop_implementation(name: &str, glue: &str) -> Declaration {
    Declaration::Function(SwiftFunction {
        name: crate::witnesses::associated::associated_drop(name),
        is_static: true,
        generics: Vec::new(),
        params: vec![param("param0", SwiftType::named(name, &[]))],
        throws: Some(panics()),
        output: SwiftType::unit(),
        requirements: Vec::new(),
        body: Some(vec![Statement::Expression(
            Expression::TypeName(SwiftType::named(glue, &[]))
                .member("drop")
                .call(vec![Expression::name("param0")])
                .tried(),
        )]),
    })
}
