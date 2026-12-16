use crate::call::TraitId;
use crate::generics::{GenericParamId, ParamOwner, TraitRef};
use crate::std_item::StdTrait;
use crate::symbol::{CrateKey, SymbolId};

use super::super::{
    AssociatedTypeId, IntType, ObjectBinding, StdAssociatedType, TraitObject, Type, Tys,
};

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
        associated: vec![ObjectBinding {
            trait_id: TraitId::Std(StdTrait::Iterator),
            arguments: Vec::new(),
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            ty: item,
        }],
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
