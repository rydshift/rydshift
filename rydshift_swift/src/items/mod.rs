//! The items of a module as Swift declarations.

pub(crate) mod adts;
mod constants;
mod impls;
mod traits;

pub(crate) use adts::{DISCRIMINANT, VARIANT, accessor, field_name};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::Generics;
use rydshift_ir::item::{Code, Function};

use crate::SwiftCodegen;
use crate::body::{Dest, Lowering};
use crate::generics::erased;
use crate::runtime::panic_type;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};
use crate::types::parameter;

/// Where a declaration of an item goes in its module's file.
pub(crate) enum Placed {
    /// In the module's namespace.
    Member(Declaration),
    /// At the file's top, as an extension of a type must be.
    FileScope(Declaration),
}

/// What a function is a member of, which decides who hands it the witnesses of its bounds.
#[derive(Clone, Copy)]
pub(crate) enum Member<'ir> {
    /// Its module's namespace: it is handed each.
    Module,
    /// The type of an impl of no trait: it is handed the impl's and its own.
    Inherent(&'ir Generics),
    /// The namespace of an impl of a type of the platform's, which no type of the crate's holds the
    /// impl's parameters of: it declares them, and is handed the impl's witnesses and its own.
    Platform(&'ir Generics),
    /// The witness of a trait impl, which holds the impl's: it is handed only its own, and
    /// is named as the trait's protocol names it.
    TraitImpl {
        parent: &'ir Generics,
        trait_id: TraitId,
    },
    /// The extension of a trait's protocol, whose `Self` witnesses the trait.
    TraitDefault(&'ir Generics),
}

/// The name of a method of an impl as its witness declares it: a method of a trait of the standard
/// library's as the runtime's protocol names it (`partial_cmp` as `partialCmp`), and any other as
/// it is.
pub(crate) fn method_name(name: &str, trait_id: TraitId) -> String {
    match trait_id {
        TraitId::Std(_) => camel_case(name),
        TraitId::User(_) => name.to_owned(),
    }
}

fn camel_case(name: &str) -> String {
    let mut parts = name.split('_');
    let mut camel = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let mut characters = part.chars();
        if let Some(first) = characters.next() {
            camel.extend(first.to_uppercase());
            camel.push_str(characters.as_str());
        }
    }
    camel
}

impl<'ir> SwiftCodegen<'ir> {
    /// A function, a static member of its module's namespace, of its type, or of its impl's:
    /// what its type parameters bound by a trait a closure meets are is known while it is.
    pub(crate) fn function(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Option<Declaration> {
        let parent = match member {
            Member::Module => None,
            Member::Inherent(parent)
            | Member::Platform(parent)
            | Member::TraitImpl { parent, .. }
            | Member::TraitDefault(parent) => Some(parent),
        };
        let mut functions = parent.map(erased).unwrap_or_default();
        functions.extend(erased(&function.generics));
        let previous = self.erased.replace(functions);
        // Each bound's witness is named by its index, the parent's bounds first.
        let bounds = parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&function.generics.bounds)
            .cloned()
            .enumerate()
            .collect();
        let outer = self.bounds.replace(bounds);
        // A function of a module or of a type's own impl is handed a function that drops a value
        // of each type parameter whose values it may drop; a trait's method is not.
        let dropped = match member {
            Member::Module | Member::Inherent(_) | Member::Platform(_) => self
                .dropped_params(
                    parent
                        .into_iter()
                        .flat_map(|generics| &generics.params)
                        .chain(&function.generics.params),
                    parent
                        .into_iter()
                        .flat_map(|generics| &generics.bounds)
                        .chain(&function.generics.bounds),
                )
                .into_iter()
                .map(|param| (param.id.clone(), format!("drop{}", parameter(&param.id))))
                .collect(),
            Member::TraitImpl { .. } | Member::TraitDefault(_) => Vec::new(),
        };
        let dropping = self.dropping.replace(dropped);
        let declared = self.declared_function(function, member);
        self.erased.replace(previous);
        self.bounds.replace(outer);
        self.dropping.replace(dropping);
        declared
    }

    fn declared_function(
        &self,
        function: &'ir Function,
        member: Member<'ir>,
    ) -> Option<Declaration> {
        let span = self.symbol_span(function.symbol);
        let Code::Body { params, body } = &function.code else {
            return self.unsupported(span, "an island function");
        };
        let Some(rust_name) = self
            .context
            .krate
            .symbols
            .get(function.symbol)
            .map(|symbol| symbol.name.clone())
        else {
            self.error_unplaced("rydshift: a function the symbol table does not name");
            return None;
        };
        let Some(place) = span.or_else(|| params.first().map(|param| param.span)) else {
            self.error_unplaced("rydshift: a function with no place in the source");
            return None;
        };
        let mut witnesses = self.type_parameters(&function.generics);
        let parent = match member {
            Member::Module => None,
            Member::Inherent(parent) => {
                self.bound_witnesses(parent, 0, place, &mut witnesses)?;
                Some(parent)
            }
            Member::Platform(parent) => {
                let own = std::mem::take(&mut witnesses.generics);
                witnesses.generics = self.type_parameters(parent).generics;
                witnesses.generics.extend(own);
                self.bound_witnesses(parent, 0, place, &mut witnesses)?;
                Some(parent)
            }
            Member::TraitImpl { parent, .. } | Member::TraitDefault(parent) => Some(parent),
        };
        let offset = parent.map_or(0, |parent| parent.bounds.len());
        self.bound_witnesses(&function.generics, offset, place, &mut witnesses)?;
        let name = match member {
            Member::TraitImpl { trait_id, .. } => method_name(&rust_name, trait_id),
            Member::Module
            | Member::Inherent(_)
            | Member::Platform(_)
            | Member::TraitDefault(_) => rust_name,
        };
        let mut lowering = Lowering::new(self, body, function.symbol);
        let mut swift_params = Vec::new();
        let mut statements = Vec::new();
        for param in params {
            if param.pattern.is_some() {
                return self.unsupported(Some(param.span), "a parameter that is a pattern");
            }
            let ty = self.swift_type(&param.ty, Some(param.span))?;
            let bound = lowering.declare(param.local, param.span);
            // A parameter is a constant in Swift: one Rust changes is copied into a variable.
            if lowering.variable(param.local) {
                let variable = lowering.redeclare(param.local, &bound);
                statements.push(Statement::Var {
                    name: variable,
                    ty: Some(ty.clone()),
                    value: Some(Expression::name(&bound)),
                });
            }
            swift_params.push(Param {
                label: None,
                name: bound,
                ty,
                inout: false,
            });
        }
        swift_params.extend(witnesses.params);
        for (param, name) in self.dropping.borrow().iter() {
            swift_params.push(Param {
                label: None,
                name: name.clone(),
                ty: SwiftType::Function {
                    params: vec![SwiftType::Named {
                        path: vec![parameter(param)],
                        arguments: Vec::new(),
                    }],
                    throws: Some(Box::new(panic_type())),
                    output: Box::new(SwiftType::unit()),
                },
                inout: false,
            });
        }
        let output = self.swift_type(&function.output, span)?;
        // The parameters are owned by the body, and dropped after its locals.
        let owned = params
            .iter()
            .filter_map(|param| {
                lowering
                    .local(param.local, param.span)
                    .map(|name| (param.local, name))
            })
            .collect();
        // What follows the body's value never runs: it returns, or never ends.
        let _ = lowering.owning(owned, place, &mut statements, |lowering, inner| {
            lowering.lower_into(&body.value, &Dest::Return, inner)
        });
        Some(Declaration::Function(SwiftFunction {
            name,
            is_static: true,
            generics: witnesses.generics,
            params: swift_params,
            throws: Some(panic_type()),
            output,
            requirements: witnesses.requirements,
            body: Some(statements),
        }))
    }
}
