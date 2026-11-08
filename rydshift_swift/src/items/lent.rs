//! A method of an impl of a trait of the crate's that takes a `&mut` of an object of the
//! runtime's where its trait takes one of a type parameter the call keeps: the impl's method takes
//! the object, which is the reference, and the protocol's requirement a `MutRef`. The witness meets the
//! requirement with a member of the protocol's types that hands the method the object the
//! reference reads, whose writes the object takes in place.

use rydshift_ir::item::{Code, Impl, RequirementCaller, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::items::inout::requirement_place;
use crate::items::names::shim_name;
use crate::runtime::Runtime;
use crate::swift::{Argument, Declaration, Expression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

/// How an impl's method takes a parameter its trait declares.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Taken {
    /// As the requirement does.
    AsDeclared,
    /// A `&mut` of an object of the runtime's, where the requirement takes a `MutRef`.
    Object,
    /// A `&mut` of a slice, a window of what it borrows, where the requirement takes a `MutRef`.
    Window,
}

/// How a method that writes a parameter as `written` takes one its trait declares as `declared`.
fn taken(declared: &Type, written: &Type) -> Taken {
    let (
        Type::Reference {
            mutable: true,
            pointee: declared,
        },
        Type::Reference {
            mutable: true,
            pointee: written,
        },
    ) = (declared, written)
    else {
        return Taken::AsDeclared;
    };
    if mutable_reference_is_object(declared) || matches!(**declared, Type::Slice(_)) {
        return Taken::AsDeclared;
    }
    if matches!(**written, Type::Slice(_)) {
        Taken::Window
    } else if mutable_reference_is_object(written) {
        Taken::Object
    } else {
        Taken::AsDeclared
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The member of the witness of `implementation`, an impl of `trait_item`, that meets the
    /// requirement of each method the impl writes taking an object of the runtime's where the
    /// requirement takes a `MutRef`.
    pub(super) fn lent_members(
        &self,
        implementation: &'ir Impl,
        trait_item: &'ir Trait,
        place: SpanId,
    ) -> Option<Vec<Declaration>> {
        let mut members = Vec::new();
        for function in &implementation.functions {
            let Code::Body { params, .. } = &function.code else {
                continue;
            };
            let Some((_, method)) = self.declared_method(implementation, function) else {
                continue;
            };
            let taking: Vec<Taken> = method
                .params
                .iter()
                .zip(params)
                .enumerate()
                .map(|(position, (declared, written))| {
                    // A requirement that takes the place `inout` takes the object as it is.
                    if requirement_place(method, position).is_some() {
                        Taken::AsDeclared
                    } else {
                        taken(declared, &written.ty)
                    }
                })
                .collect();
            let output_taking = taken(&method.output, &function.output);
            if !taking
                .iter()
                .any(|taken| matches!(taken, Taken::Object | Taken::Window))
                && output_taking == Taken::AsDeclared
            {
                continue;
            }
            let Some(own) = own_bound(trait_item) else {
                self.error(place, "rydshift: a trait without its bound of `Self`");
                return None;
            };
            let requirement =
                self.trait_scoped(trait_item, own, || self.requirement(method, trait_item))?;
            let Declaration::Function(mut requirement) = requirement else {
                self.error(
                    place,
                    "rydshift: a requirement of a trait that is no function",
                );
                return None;
            };
            let Some(name) = self.symbol_name(method.symbol) else {
                self.error(place, "rydshift: a method the symbol table does not name");
                return None;
            };
            // The requirement's generics are named apart from the witness's, which they would
            // shadow.
            let names: Vec<(String, String)> = requirement
                .generics
                .iter()
                .map(|generic| (generic.name.clone(), format!("Lent{}", generic.name)))
                .collect();
            for generic in &mut requirement.generics {
                generic.name = format!("Lent{}", generic.name);
                generic.conforms = generic.conforms.as_ref().map(|kind| kind.renamed(&names));
            }
            for param in &mut requirement.params {
                param.ty = param.ty.renamed(&names);
            }
            for clause in &mut requirement.requirements {
                clause.left = clause.left.renamed(&names);
                clause.right = clause.right.renamed(&names);
            }
            requirement.output = requirement.output.renamed(&names);
            if let Some(throws) = &mut requirement.throws {
                throws.ty = throws.ty.renamed(&names);
            }
            // The requirement's parameters are the method's, then what it is handed beside them,
            // which the method is handed alike.
            let arguments: Vec<Expression> = requirement
                .params
                .iter()
                .enumerate()
                .map(|(position, param)| {
                    let handed = Expression::Name(param.name.clone());
                    match taking.get(position) {
                        Some(Taken::Object) => handed.member("value"),
                        Some(Taken::Window) => {
                            Runtime::MutSlice.value().call_labelled("slice", handed)
                        }
                        Some(Taken::AsDeclared) | None if param.inout => {
                            Expression::InOut(Box::new(handed))
                        }
                        Some(Taken::AsDeclared) | None => handed,
                    }
                })
                .collect();
            // What calls the method `called` names with `arguments`, and gives what it gives.
            let calling = |called: &str, arguments: Vec<Expression>| -> Option<Vec<Statement>> {
                let called = Expression::TypeName(SwiftType::Conforming)
                    .member(called)
                    .call(arguments)
                    .tried();
                Some(match output_taking {
                    Taken::AsDeclared => vec![Statement::Return(Some(called))],
                    Taken::Object => {
                        let lent = "_lentResult".to_owned();
                        let written = "_lentWritten".to_owned();
                        let output = self.swift_type(&function.output, Some(place))?;
                        let set = vec![Statement::Let {
                            name: "_".to_owned(),
                            ty: None,
                            value: Some(
                                Expression::name(&lent)
                                    .member("replace")
                                    .call_labelled("with", Expression::name(&written)),
                            ),
                        }];
                        vec![
                            Statement::Let {
                                name: lent.clone(),
                                ty: Some(output.clone()),
                                value: Some(called),
                            },
                            Statement::Return(Some(Runtime::MutRef.value().call_with(vec![
                                Argument {
                                    label: Some("get".to_owned()),
                                    value: Expression::Closure {
                                        params: Vec::new(),
                                        throws: None,
                                        output: output.clone(),
                                        body: vec![Statement::Return(Some(Expression::name(
                                            &lent,
                                        )))],
                                    },
                                },
                                Argument {
                                    label: Some("set".to_owned()),
                                    value: Expression::Closure {
                                        params: vec![(written, output)],
                                        throws: None,
                                        output: SwiftType::unit(),
                                        body: set,
                                    },
                                },
                            ]))),
                        ]
                    }
                    Taken::Window => vec![Statement::Return(Some(called.member("lent")))],
                })
            };
            // Where only some impl tracks the method, a trait object's entry calls the shim,
            // which takes no location and calls the method's own shim.
            if method.caller == RequirementCaller::ImplTracked {
                let mut shim = requirement.clone();
                shim.name = shim_name(&shim.name);
                shim.params.pop();
                let mut unlocated = arguments.clone();
                unlocated.pop();
                shim.body = Some(calling(&shim_name(&name), unlocated)?);
                members.push(Declaration::Function(shim));
            }
            requirement.body = Some(calling(&name, arguments)?);
            members.push(Declaration::Function(requirement));
        }
        Some(members)
    }
}
