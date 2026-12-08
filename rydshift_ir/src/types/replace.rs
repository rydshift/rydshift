//! A type with parts of it replaced: the one walk every substitution of a back end goes through,
//! so that a projection, a function's or a trait object's types are substituted as the rest are.

use crate::call::ConstArgument;
use crate::expression::Literal;
use crate::generics::{GenericArgument, GenericParamId, TraitRef};

use super::{ArrayLength, Captures, ComputedLength, TraitObject, Ty, Type, Tys};

impl Type {
    /// The type with each part of it that `replace` gives a replacement for replaced, outermost
    /// first: a part replaced is not walked again.
    pub fn replaced(&self, replace: &impl Fn(&Type) -> Option<Type>) -> Type {
        if let Some(replaced) = replace(self) {
            return replaced;
        }
        let each = |parts: &[Type]| -> Vec<Type> {
            parts.iter().map(|part| part.replaced(replace)).collect()
        };
        match self {
            Type::Reference { mutable, pointee } => Type::Reference {
                mutable: *mutable,
                pointee: Ty::new(pointee.replaced(replace)),
            },
            Type::Tuple(parts) => Type::Tuple(Tys::new(each(parts))),
            Type::Array { element, length } => Type::Array {
                element: Ty::new(element.replaced(replace)),
                length: length.clone(),
            },
            Type::Slice(element) => Type::Slice(Ty::new(element.replaced(replace))),
            Type::Function {
                params,
                output,
                captures,
                cloning,
                caller,
            } => Type::Function {
                params: Tys::new(each(params)),
                output: Ty::new(output.replaced(replace)),
                captures: match captures {
                    Captures::Owned(owned) => Captures::Owned(Tys::new(each(owned))),
                    Captures::None => Captures::None,
                    Captures::Pointer => Captures::Pointer,
                    Captures::Unknown => Captures::Unknown,
                },
                cloning: *cloning,
                caller: *caller,
            },
            Type::TraitObject(object) => Type::TraitObject(Box::new(TraitObject {
                trait_id: object.trait_id,
                arguments: object
                    .arguments
                    .iter()
                    .map(|argument| argument.map_type(|ty| ty.replaced(replace)))
                    .collect(),
                associated: object
                    .associated
                    .iter()
                    .map(|(id, ty)| (id.clone(), ty.replaced(replace)))
                    .collect(),
            })),
            Type::Adt(symbol, parts, consts) => {
                Type::Adt(*symbol, Tys::new(each(parts)), consts.clone())
            }
            Type::Std(std_type, parts) => Type::Std(*std_type, Tys::new(each(parts))),
            Type::Projection {
                trait_ref,
                associated,
            } => Type::Projection {
                trait_ref: Box::new(trait_ref.map_types(|part| part.replaced(replace))),
                associated: associated.clone(),
            },
            Type::Host(host) => Type::Host(Box::new(
                host.map_arguments(|argument| argument.replaced(replace)),
            )),
            Type::Parameter(_)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => self.clone(),
        }
    }

    /// The type with each type parameter that `replace` gives a type for replaced by it.
    pub fn with_parameters(&self, replace: &impl Fn(&GenericParamId) -> Option<Type>) -> Type {
        self.replaced(&|part| match part {
            Type::Parameter(parameter) => replace(parameter),
            Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Projection { .. }
            | Type::Host(_)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => None,
        })
    }
}

impl Type {
    /// The type with each parameter that `replace` gives an argument for replaced by it: a type
    /// parameter by a type, and a const parameter by a constant wherever a type names one, as an
    /// argument of a projection, of a type of the crate's or of a trait object, or as an array's
    /// length.
    pub fn with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Type {
        self.replaced(&|part| match part {
            Type::Parameter(parameter) => match replace(parameter)? {
                GenericArgument::Type(ty) => Some(ty),
                GenericArgument::Const(_) => None,
            },
            Type::Projection {
                trait_ref,
                associated,
            } => Some(Type::Projection {
                trait_ref: Box::new(trait_ref.with_arguments(replace)),
                associated: associated.clone(),
            }),
            Type::Adt(symbol, parts, consts) => Some(Type::Adt(
                *symbol,
                parts
                    .iter()
                    .map(|part| part.with_arguments(replace))
                    .collect(),
                Box::new(
                    consts
                        .iter()
                        .map(|constant| constant.with_arguments(replace))
                        .collect(),
                ),
            )),
            Type::Array { element, length } => Some(Type::Array {
                element: Ty::new(element.with_arguments(replace)),
                length: length.with_arguments(replace),
            }),
            Type::TraitObject(object) => Some(Type::TraitObject(Box::new(TraitObject {
                trait_id: object.trait_id,
                arguments: arguments_with(&object.arguments, replace),
                associated: object
                    .associated
                    .iter()
                    .map(|(id, ty)| (id.clone(), ty.with_arguments(replace)))
                    .collect(),
            }))),
            Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::Std(..)
            | Type::Host(_)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => None,
        })
    }
}

impl TraitRef {
    /// The trait reference with each parameter `replace` gives an argument for replaced by it, in
    /// its type and its arguments (`Type::with_arguments`).
    pub fn with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Self {
        Self {
            trait_id: self.trait_id,
            self_ty: self.self_ty.with_arguments(replace),
            arguments: arguments_with(&self.arguments, replace),
        }
    }
}

fn arguments_with(
    arguments: &[GenericArgument],
    replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
) -> Vec<GenericArgument> {
    arguments
        .iter()
        .map(|argument| match argument {
            GenericArgument::Type(ty) => GenericArgument::Type(ty.with_arguments(replace)),
            GenericArgument::Const(constant) => {
                GenericArgument::Const(constant.with_arguments(replace))
            }
        })
        .collect()
}

impl ConstArgument {
    /// The constant, where it is a const parameter `replace` gives a constant for, that constant.
    /// One computed of parameters keeps them, as rustc's spelling of it identifies it.
    pub fn with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Self {
        match self {
            Self::Parameter(parameter) => match replace(parameter) {
                Some(GenericArgument::Const(constant)) => constant,
                Some(GenericArgument::Type(_)) | None => self.clone(),
            },
            Self::Value { .. } | Self::Built { .. } => self.clone(),
        }
    }
}

impl ArrayLength {
    /// The length, where it is a const parameter `replace` gives a constant for, that constant.
    pub fn with_arguments(
        &self,
        replace: &impl Fn(&GenericParamId) -> Option<GenericArgument>,
    ) -> Self {
        let Self::Parameter(parameter) = self else {
            return self.clone();
        };
        match replace(parameter) {
            Some(GenericArgument::Const(ConstArgument::Parameter(other))) => Self::Parameter(other),
            Some(GenericArgument::Const(ConstArgument::Value {
                value:
                    Literal::Int {
                        magnitude,
                        negative: false,
                    },
                ..
            })) => u64::try_from(magnitude).map_or_else(|_| self.clone(), Self::Constant),
            Some(GenericArgument::Const(ConstArgument::Built { expression, key })) => {
                Self::Computed(ComputedLength { expression, key })
            }
            Some(
                GenericArgument::Const(ConstArgument::Value { .. }) | GenericArgument::Type(_),
            )
            | None => self.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::call::TraitId;
    use crate::generics::{GenericParamId, ParamOwner, TraitRef};
    use crate::std_item::StdTrait;
    use crate::symbol::{CrateKey, SymbolId};

    use super::super::{AssociatedTypeId, IntType, StdAssociatedType, TraitObject, Type, Tys};

    fn parameter(name: &str) -> Type {
        Type::Parameter(GenericParamId {
            index: 0,
            name: name.to_owned(),
            is_self: false,
            owner: ParamOwner::Item(SymbolId {
                krate: CrateKey(0),
                index: 0,
            }),
        })
    }

    fn item_of(ty: Type) -> Type {
        Type::Projection {
            trait_ref: Box::new(TraitRef {
                trait_id: TraitId::Std(StdTrait::Iterator),
                self_ty: ty,
                arguments: Vec::new(),
            }),
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
        }
    }

    fn iterator_of(item: Type) -> Type {
        Type::TraitObject(Box::new(TraitObject {
            trait_id: TraitId::Std(StdTrait::Iterator),
            arguments: Vec::new(),
            associated: vec![(AssociatedTypeId::Std(StdAssociatedType::Item), item)],
        }))
    }

    fn bytes(parameter: &GenericParamId) -> Option<Type> {
        (parameter.name == "S").then_some(Type::Int(IntType::U8))
    }

    #[test]
    fn a_parameter_a_projection_is_of_is_replaced() {
        let projected = Type::Tuple(Tys::new(vec![
            item_of(item_of(parameter("S"))),
            parameter("T"),
        ]));
        assert_eq!(
            projected.with_parameters(&bytes),
            Type::Tuple(Tys::new(vec![
                item_of(item_of(Type::Int(IntType::U8))),
                parameter("T")
            ]))
        );
    }

    #[test]
    fn a_parameter_a_trait_object_fixes_is_replaced() {
        assert_eq!(
            iterator_of(parameter("S")).with_parameters(&bytes),
            iterator_of(Type::Int(IntType::U8))
        );
    }

    #[test]
    fn a_part_replaced_is_not_walked_again() {
        let replaced = item_of(parameter("S")).replaced(&|part| {
            if matches!(part, Type::Projection { .. }) {
                Some(item_of(item_of(parameter("S"))))
            } else {
                matches!(part, Type::Parameter(_)).then_some(Type::Unit)
            }
        });
        assert_eq!(replaced, item_of(item_of(parameter("S"))));
    }
}
