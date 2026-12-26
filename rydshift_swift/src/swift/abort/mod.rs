//! What a program that aborts on a panic is written as. It links the runtime written for it
//! (`mirror/swift-aborting`), in which a panic ends the process where it begins, so nothing
//! throws but the cancellation of a future dropped while its body is suspended. Nothing of the
//! program throws a panic either: each `try` of one goes, a function or a closure that throws only
//! one throws nothing, and so does a function type, but one that takes a resumption; a `catch`
//! of a `do` that can then throw nothing goes, and a `throw` with nothing left to throw out of,
//! which nothing reaches, ends the process.

mod code;
mod machines;
mod types;
mod unread;

use self::code::{expression, statements};
use self::machines::cancelling;
use self::types::{generics, params, requirements, ty, types};
use self::unread::unread;
use super::bodies::rewrite_declaration_bodies;
use super::{Case, Declaration, File, Function, Thrown, Throws};

/// `file` as a program that aborts on a panic is written.
pub fn aborting(file: File) -> File {
    File {
        imports: file.imports,
        declarations: declarations(file.declarations),
    }
}

/// Rewrites bindings no code reads to `_`, while preserving evaluation of their values.
pub fn removing_unread(mut file: File) -> File {
    for declaration in &mut file.declarations {
        rewrite_declaration_bodies(declaration, &mut unread);
    }
    file
}

/// Whether what a statement runs in may throw out of it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Thrower {
    /// A function or a closure that throws, or the body of a `do` that catches.
    Throws,
    /// What throws nothing.
    Nothing,
}

impl Thrower {
    pub(super) fn of(throws: Option<&Throws>) -> Thrower {
        match throws {
            Some(_) => Thrower::Throws,
            None => Thrower::Nothing,
        }
    }
}

fn declarations(declarations: Vec<Declaration>) -> Vec<Declaration> {
    declarations.into_iter().map(declaration).collect()
}

fn declaration(declaration: Declaration) -> Declaration {
    match declaration {
        Declaration::Function(declared) => Declaration::Function(function(declared)),
        Declaration::Disfavored(declared) => Declaration::Disfavored(function(declared)),
        Declaration::MainActor(inner) => {
            Declaration::MainActor(Box::new(self::declaration(*inner)))
        }
        Declaration::Entry(declared) => Declaration::Entry(function(declared)),
        Declaration::Namespace { name, members } => Declaration::Namespace {
            name,
            members: declarations(members),
        },
        Declaration::Extension {
            path,
            requirements: required,
            members,
        } => Declaration::Extension {
            path,
            requirements: requirements(required),
            members: declarations(members),
        },
        Declaration::Conformance {
            path,
            protocol,
            requirements: required,
            members,
        } => Declaration::Conformance {
            path,
            protocol: ty(protocol),
            requirements: requirements(required),
            members: declarations(members),
        },
        Declaration::Struct {
            name,
            generics,
            conforms,
            requirements: required,
            members,
        } => Declaration::Struct {
            name,
            generics,
            conforms: types(conforms),
            requirements: requirements(required),
            members: declarations(members),
        },
        Declaration::GenericStruct {
            name,
            generics: declared,
            conforms,
            requirements: required,
            members,
        } => Declaration::GenericStruct {
            name,
            generics: generics(declared),
            conforms: types(conforms),
            requirements: requirements(required),
            members: declarations(members),
        },
        Declaration::Enum {
            name,
            generics,
            requirements: required,
            cases,
            members,
        } => Declaration::Enum {
            name,
            generics,
            requirements: requirements(required),
            cases: cases
                .into_iter()
                .map(|declared| Case {
                    name: declared.name,
                    indirect: declared.indirect,
                    fields: declared
                        .fields
                        .into_iter()
                        .map(|(label, field)| (label, ty(field)))
                        .collect(),
                })
                .collect(),
            members: declarations(members),
        },
        Declaration::Stored { name, ty: stored } => Declaration::Stored {
            name,
            ty: ty(stored),
        },
        Declaration::Computed {
            name,
            ty: computed,
            get,
            set,
        } => Declaration::Computed {
            name,
            ty: ty(computed),
            get: statements(get, Thrower::Nothing),
            set: set.map(|set| statements(set, Thrower::Nothing)),
        },
        Declaration::StaticComputed {
            name,
            ty: computed,
            get,
            set,
        } => Declaration::StaticComputed {
            name,
            ty: ty(computed),
            get: statements(get, Thrower::Nothing),
            set: set.map(|set| statements(set, Thrower::Nothing)),
        },
        Declaration::Initializer {
            params: taken,
            body,
        } => Declaration::Initializer {
            params: params(taken),
            body: statements(body, Thrower::Nothing),
        },
        Declaration::OverridingInitializer {
            params: taken,
            body,
        } => Declaration::OverridingInitializer {
            params: params(taken),
            body: statements(body, Thrower::Nothing),
        },
        Declaration::Override(declared) => Declaration::Override(function(declared)),
        Declaration::Private(declared) => Declaration::Private(function(declared)),
        Declaration::Static {
            name,
            ty: stored,
            value,
        } => Declaration::Static {
            name,
            ty: ty(stored),
            value: expression(value),
        },
        Declaration::Protocol {
            name,
            primary_associated,
            conforms,
            requirements: required,
            members,
        } => Declaration::Protocol {
            name,
            primary_associated,
            conforms: types(conforms),
            requirements: requirements(required),
            members: declarations(members),
        },
        Declaration::AssociatedType {
            name,
            conforms,
            default,
            requirements: required,
        } => Declaration::AssociatedType {
            name,
            conforms: conforms.map(ty),
            default: default.map(ty),
            requirements: requirements(required),
        },
        Declaration::TypeAlias { name, ty: aliased } => Declaration::TypeAlias {
            name,
            ty: ty(aliased),
        },
        Declaration::Class {
            name,
            superclass,
            conforms,
            members,
        } => Declaration::Class {
            name,
            superclass: ty(superclass),
            conforms: types(conforms),
            members: declarations(members),
        },
        Declaration::FinalClass {
            name,
            generics: declared,
            superclass,
            requirements: required,
            members,
        } => Declaration::FinalClass {
            name,
            generics: generics(declared),
            superclass: ty(superclass),
            requirements: requirements(required),
            members: declarations(cancelling(members)),
        },
        Declaration::Deinit(body) => Declaration::Deinit(statements(body, Thrower::Nothing)),
        Declaration::Witness {
            name,
            generics: declared,
            conforms,
            requirements: required,
            members,
        } => Declaration::Witness {
            name,
            generics: generics(declared),
            conforms: types(conforms),
            requirements: requirements(required),
            members: declarations(members),
        },
    }
}

/// `declared` without what it throws where that is a panic alone.
pub(super) fn function(declared: Function) -> Function {
    let throws = unpanicked(declared.throws);
    let thrower = Thrower::of(throws.as_ref());
    Function {
        name: declared.name,
        is_static: declared.is_static,
        generics: generics(declared.generics),
        params: params(declared.params),
        throws,
        output: ty(declared.output),
        requirements: requirements(declared.requirements),
        body: declared.body.map(|body| statements(body, thrower)),
    }
}

/// What throws as `throws` says, but a panic: nothing throws one.
pub(super) fn unpanicked(throws: Option<Throws>) -> Option<Throws> {
    throws.filter(|throws| throws.thrown != Thrown::Panic)
}
