//! A type of a program that aborts on a panic: a function type of what throws a panic alone
//! throws nothing, but one that takes a resumption.

use super::super::{Generic, Param, Requirement, Type};
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;

pub(super) fn params(taken: Vec<Param>) -> Vec<Param> {
    taken
        .into_iter()
        .map(|param| Param {
            escaping: true,
            ty: ty(param.ty),
            ..param
        })
        .collect()
}

pub(super) fn generics(declared: Vec<Generic>) -> Vec<Generic> {
    declared
        .into_iter()
        .map(|generic| Generic {
            name: generic.name,
            conforms: generic.conforms.map(ty),
        })
        .collect()
}

pub(super) fn requirements(required: Vec<Requirement>) -> Vec<Requirement> {
    required
        .into_iter()
        .map(|requirement| Requirement {
            left: ty(requirement.left),
            relation: requirement.relation,
            right: ty(requirement.right),
        })
        .collect()
}

pub(super) fn types(written: Vec<Type>) -> Vec<Type> {
    written.into_iter().map(ty).collect()
}

/// `written` with each function type in it of what throws nothing where it threw a panic alone:
/// what takes a resumption throws the cancellation of the future it steps.
pub(super) fn ty(written: Type) -> Type {
    match written {
        Type::Named { path, arguments } => Type::Named {
            path,
            arguments: types(arguments),
        },
        Type::Tuple(parts) => Type::Tuple(types(parts)),
        Type::Metatype(base) => Type::Metatype(Box::new(ty(*base))),
        Type::Function {
            params: taken,
            throws,
            output,
        } => {
            let resumes = taken.iter().any(resumption);
            Type::Function {
                params: types(taken),
                throws: throws.filter(|thrown| resumes || **thrown != panic_type()),
                output: Box::new(ty(*output)),
            }
        }
        Type::Conforming => Type::Conforming,
        Type::Any => Type::Any,
        Type::Existential(base) => Type::Existential(Box::new(ty(*base))),
        Type::Opaque(protocols) => Type::Opaque(types(protocols)),
        Type::Member {
            base,
            name,
            arguments,
        } => Type::Member {
            base: Box::new(ty(*base)),
            name,
            arguments: types(arguments),
        },
    }
}

/// Whether `taken` is the runtime's `Resumption`.
pub(super) fn resumption(taken: &Type) -> bool {
    *taken == Runtime::Resumption.ty(Vec::new())
}
