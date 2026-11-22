//! A type with parts of it replaced: the one walk every substitution of a back end goes through,
//! so that a projection, a function's or a trait object's types are substituted as the rest are.

use crate::generics::GenericParamId;

use super::{Captures, TraitObject, Type};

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
                pointee: Box::new(pointee.replaced(replace)),
            },
            Type::Tuple(parts) => Type::Tuple(each(parts)),
            Type::Array { element, length } => Type::Array {
                element: Box::new(element.replaced(replace)),
                length: length.clone(),
            },
            Type::Slice(element) => Type::Slice(Box::new(element.replaced(replace))),
            Type::Function {
                params,
                output,
                captures,
                cloning,
                caller,
            } => Type::Function {
                params: each(params),
                output: Box::new(output.replaced(replace)),
                captures: match captures {
                    Captures::Owned(owned) => Captures::Owned(each(owned)),
                    Captures::None => Captures::None,
                    Captures::Unknown => Captures::Unknown,
                },
                cloning: *cloning,
                caller: *caller,
            },
            Type::TraitObject(object) => Type::TraitObject(Box::new(TraitObject {
                trait_id: object.trait_id,
                arguments: each(&object.arguments),
                associated: object
                    .associated
                    .iter()
                    .map(|(id, ty)| (id.clone(), ty.replaced(replace)))
                    .collect(),
            })),
            Type::Adt(symbol, parts, consts) => Type::Adt(*symbol, each(parts), consts.clone()),
            Type::Std(std_type, parts) => Type::Std(*std_type, each(parts)),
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

#[cfg(test)]
mod tests {
    use crate::call::TraitId;
    use crate::generics::{GenericParamId, ParamOwner, TraitRef};
    use crate::std_item::StdTrait;
    use crate::symbol::{CrateKey, SymbolId};

    use super::super::{AssociatedTypeId, IntType, StdAssociatedType, TraitObject, Type};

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
        let projected = Type::Tuple(vec![item_of(item_of(parameter("S"))), parameter("T")]);
        assert_eq!(
            projected.with_parameters(&bytes),
            Type::Tuple(vec![
                item_of(item_of(Type::Int(IntType::U8))),
                parameter("T")
            ])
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
