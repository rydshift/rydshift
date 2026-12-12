//! The constants of the values a type holds that only the code naming it can give: what glue
//! written apart from that code is handed, each a parameter of the glue's own.

use crate::call::ConstArgument;
use crate::generics::{GenericParamId, ParamOwner, Placeholder};
use crate::symbol::SymbolId;

use super::{Ty, Type, Tys};

/// A constant a type's glue is handed, and the parameter that stands for it there.
#[derive(Clone, Debug)]
pub struct HandedConstant {
    pub param: GenericParamId,
    pub argument: ConstArgument,
    /// The type it is an argument of, and its place among that type's const parameters.
    pub adt: SymbolId,
    pub position: usize,
}

/// The parameter that stands for the constant at `index` among those glue is handed.
fn glue_constant(index: usize) -> GenericParamId {
    GenericParamId {
        index: u32::MAX,
        name: format!("const{index}"),
        is_self: false,
        owner: ParamOwner::Placeholder(Placeholder::GlueConstant),
    }
}

impl Type {
    /// The type with each constant of a value it holds that reads a const parameter replaced by a
    /// parameter of its own, which follows `handed`. What a projection, a reference, a function or
    /// a trait object names is dropped by what its holder is handed, or not at all.
    pub fn with_constants_handed(&self, handed: &mut Vec<HandedConstant>) -> Type {
        let mut each = |parts: &Tys| {
            Tys::new(
                parts
                    .iter()
                    .map(|part| part.with_constants_handed(handed))
                    .collect(),
            )
        };
        match self {
            Type::Tuple(parts) => Type::Tuple(each(parts)),
            Type::Std(std_type, parts) => Type::Std(*std_type, each(parts)),
            Type::Array { element, length } => Type::Array {
                element: Ty::new(element.with_constants_handed(handed)),
                length: length.clone(),
            },
            Type::Slice(element) => Type::Slice(Ty::new(element.with_constants_handed(handed))),
            Type::Adt(symbol, parts, constants) => {
                let parts = each(parts);
                let constants = constants
                    .iter()
                    .enumerate()
                    .map(|(position, constant)| {
                        if !constant.mentions_parameters() {
                            return constant.clone();
                        }
                        let param = glue_constant(handed.len());
                        handed.push(HandedConstant {
                            param: param.clone(),
                            argument: constant.clone(),
                            adt: *symbol,
                            position,
                        });
                        ConstArgument::Parameter(param)
                    })
                    .collect();
                Type::Adt(*symbol, parts, Box::new(constants))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.clone(),
        }
    }
}
