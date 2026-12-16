//! A generic island function reached through an export for each instance the program makes of it:
//! declared generic as any function of its member is, its generic arguments pick the instance as
//! it runs, whose arguments and answer cross as the types they are there
//! (`docs/whitepaper/generic-islands.md`).

use rydshift_ir::generics::Generics;
use rydshift_ir::island::home::{Instance, Instances, Island};
use rydshift_ir::item::{Function, Lending};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::island_member;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::body::scope::MachineScope;
use crate::items::Member;
use crate::runtime::island::IslandMember;
use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Expression, Function as SwiftFunction, Literal, Statement};

/// A generic island function as one of its instances is called.
struct Instanced<'call, 'ir> {
    function: &'ir Function,
    parent: Option<&'ir Generics>,
    island: &'ir Island,
    /// Each parameter's name, and whether it is taken `inout`.
    arguments: &'call [(&'ir Type, String, Lending)],
    place: SpanId,
}

impl<'ir> SwiftCodegen<'ir> {
    /// The function generated for `function`, a member of `member`, a generic one reached at each
    /// of `instances`.
    pub(crate) fn instances_binding(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
        island: &'ir Island,
        instances: &'ir Instances,
    ) -> Option<Declaration> {
        let (place, rust_name) = self.bound_name(function)?;
        self.import_island()?;
        let (mut signature, mut lowering) =
            self.member_signature(function, member, rust_name, place, &instances.body)?;
        let (mut params, arguments) =
            self.binding_params(function, island, &mut lowering, place)?;
        self.trailing_params(function, member, &mut signature, &mut params);
        lowering.set_machine_scope(MachineScope {
            generics: signature.witnesses.generics.clone(),
            requirements: signature.witnesses.requirements.clone(),
            inputs: params.clone(),
            conforming: match member {
                Member::TraitDefault(trait_item) => Some(self.default_scope(trait_item)?),
                Member::Module
                | Member::Inherent(_)
                | Member::Platform(_)
                | Member::TraitImpl { .. } => None,
            },
        });
        let instanced = Instanced {
            function,
            parent: match member {
                Member::Module => None,
                Member::Inherent(parent)
                | Member::Platform(parent)
                | Member::TraitImpl { parent, .. } => Some(parent),
                Member::TraitDefault(trait_item) => Some(&trait_item.generics),
            },
            island,
            arguments: &arguments,
            place,
        };
        let mut body = Vec::new();
        for instance in &instances.each {
            let condition = lowering.value(&instance.condition, &mut body)?;
            body.push(Statement::If {
                condition,
                then: self.instance_call(&mut lowering, &instanced, instance)?,
                otherwise: None,
            });
        }
        // Translated code makes no other: what makes one is in an island itself.
        body.push(Statement::Expression(
            island_member(IslandMember::Broken).call(vec![Expression::Literal(Literal::String(
                "the island has no export for the instance of a generic function that was called"
                    .to_owned(),
            ))]),
        ));
        Some(Declaration::Function(SwiftFunction {
            name: signature.name,
            is_static: true,
            generics: signature.witnesses.generics,
            params,
            throws: Some(panics()),
            output: self.swift_type(&function.output, Some(place))?,
            requirements: signature.witnesses.requirements,
            body: Some(body),
        }))
    }

    /// The call of `instance`'s export, each argument and what it gives held as the types they
    /// are there. A place taken `inout` is a variable of the instance's type, written back however
    /// the call ends.
    fn instance_call(
        &self,
        lowering: &mut Lowering<'ir, '_>,
        instanced: &Instanced<'_, 'ir>,
        instance: &'ir Instance,
    ) -> Option<Vec<Statement>> {
        let Instanced {
            function,
            parent,
            island,
            arguments,
            place,
        } = *instanced;
        let instantiation = self.instance_of(function, parent, island, instance);
        let mut body = Vec::new();
        let mut taken = Vec::new();
        for ((declared, name, lending), ty) in arguments.iter().zip(&instance.params) {
            if *declared == ty {
                taken.push((ty, name.clone(), *lending));
                continue;
            }
            let own = lowering.fresh(name);
            match (lending, declared) {
                (
                    Lending::Passed,
                    Type::Reference {
                        mutable: true,
                        pointee,
                    },
                ) => {
                    let value = lowering.as_instance(
                        Expression::name(name),
                        pointee,
                        &instantiation,
                        place,
                        &mut body,
                    )?;
                    body.push(Statement::Var {
                        name: own.clone(),
                        ty: None,
                        value: Some(value),
                    });
                    let mut back = Vec::new();
                    let value = lowering.of_instance(
                        Expression::name(&own),
                        pointee,
                        &instantiation,
                        place,
                        &mut back,
                    )?;
                    back.push(Statement::Assign {
                        target: Expression::name(name),
                        value,
                    });
                    body.push(Statement::Defer(back));
                }
                (Lending::Passed | Lending::Kept, declared) => {
                    let value = lowering.as_instance(
                        Expression::name(name),
                        declared,
                        &instantiation,
                        place,
                        &mut body,
                    )?;
                    body.push(Statement::Let {
                        name: own.clone(),
                        ty: None,
                        value: Some(value),
                    });
                }
            }
            taken.push((ty, own, *lending));
        }
        let called = match &instance.proxied {
            Some(proxied) => self.proxied_call(
                lowering,
                (&instance.export, proxied),
                &instance.output,
                &taken,
                place,
            )?,
            None => self.whole_call(&instance.export, &instance.output, &taken, lowering, place)?,
        };
        let same = function.output == instance.output;
        if same && instance.output != Type::Unit {
            body.extend(called);
            return Some(body);
        }
        let name = lowering.fresh("called");
        body.push(Statement::Local(SwiftFunction {
            name: name.clone(),
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: Some(panics()),
            output: self.swift_type(&instance.output, Some(place))?,
            requirements: Vec::new(),
            body: Some(called),
        }));
        let answered = Expression::Name(name).call(Vec::new()).tried();
        if same || instance.output == Type::Never {
            body.push(Statement::Expression(answered));
            if same {
                body.push(Statement::Return(None));
            }
            return Some(body);
        }
        let given = lowering.fresh("given");
        body.push(Statement::Let {
            name: given.clone(),
            ty: Some(self.swift_type(&instance.output, Some(place))?),
            value: Some(answered),
        });
        let value = lowering.of_instance(
            Expression::Name(given),
            &function.output,
            &instantiation,
            place,
            &mut body,
        )?;
        body.push(Statement::Return(Some(value)));
        Some(body)
    }
}
