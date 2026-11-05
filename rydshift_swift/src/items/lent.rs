//! A method of an impl of a trait of the crate's that takes a `&mut` of an object of the
//! runtime's where its trait takes one of a type parameter: the impl's method takes the object,
//! which is the reference, and the protocol's requirement a `MutRef`. The witness meets the
//! requirement with a member of the protocol's types that hands the method the object the
//! reference reads, whose writes the object takes in place.

use rydshift_ir::item::{Code, Impl, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::swift::{Declaration, Expression, Statement, Type as SwiftType};
use crate::types::changed_in_place;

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
    if changed_in_place(declared) || matches!(**declared, Type::Slice(_)) {
        return Taken::AsDeclared;
    }
    if matches!(**written, Type::Slice(_)) {
        Taken::Window
    } else if changed_in_place(written) {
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
                .map(|(declared, written)| taken(declared, &written.ty))
                .collect();
            if taking.contains(&Taken::Window) {
                return self.unsupported(
                    Some(place),
                    "a method of a trait impl that takes a `&mut` of a slice where its trait takes one of a type parameter",
                );
            }
            if !taking.contains(&Taken::Object) {
                continue;
            }
            if taken(&method.output, &function.output) != Taken::AsDeclared {
                return self.unsupported(
                    Some(place),
                    "a method of a trait impl that gives a `&mut` of an object of the runtime's or of a slice where its trait gives one of a type parameter",
                );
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
            let arguments = requirement
                .params
                .iter()
                .enumerate()
                .map(|(position, param)| {
                    let handed = Expression::Name(param.name.clone());
                    if taking.get(position) == Some(&Taken::Object) {
                        handed.member("value")
                    } else if param.inout {
                        Expression::InOut(Box::new(handed))
                    } else {
                        handed
                    }
                })
                .collect();
            requirement.body = Some(vec![Statement::Return(Some(
                Expression::TypeName(SwiftType::Conforming)
                    .member(&name)
                    .call(arguments)
                    .tried(),
            ))]);
            members.push(Declaration::Function(requirement));
        }
        Some(members)
    }
}
