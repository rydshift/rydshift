//! A type as another build numbers the items it names: a published translation's types, which the
//! build that imports it names by its own ids of the same items (`places::PublishedAddressed`).

mod constants;
mod proofs;

use std::cell::{Cell, RefCell};

use super::{
    ArrayLength, AssociatedTypeId, Captures, ComputedLength, ObjectBinding, TraitObject, Ty, Type,
    Tys,
};
use crate::call::{ConstArgument, TraitId};
use crate::generics::{GenericArgument, GenericParamId, ParamOwner, TraitRef};
use crate::host::HostType;
use crate::host::swift::SwiftHostType;
use crate::layout::LayoutSite;
use crate::symbol::SymbolId;

/// What a type holds that the build it is named again in has no name for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unmapped {
    /// An item the map gives no id for.
    Item(SymbolId),
    /// What a site of the publishing build hands, an index into that build's own tables.
    Site(LayoutSite),
    /// An expression in a constant's place that no constant is made of.
    NoConstant,
}

/// What maps the publishing build's id of an item to the importing build's, `None` where it has
/// none.
type Map<'map> = &'map dyn Fn(SymbolId) -> Option<SymbolId>;

fn symbol(map: Map<'_>, symbol: SymbolId) -> Result<SymbolId, Unmapped> {
    map(symbol).ok_or(Unmapped::Item(symbol))
}

fn types(map: Map<'_>, parts: &[Type]) -> Result<Vec<Type>, Unmapped> {
    parts.iter().map(|part| part.rekeyed(map)).collect()
}

fn tys(map: Map<'_>, parts: &Tys) -> Result<Tys, Unmapped> {
    types(map, parts).map(Tys::new)
}

fn ty(map: Map<'_>, part: &Ty) -> Result<Ty, Unmapped> {
    part.rekeyed(map).map(Ty::new)
}

fn parameter(map: Map<'_>, parameter: &GenericParamId) -> Result<GenericParamId, Unmapped> {
    let owner = match parameter.owner {
        ParamOwner::Item(item) => ParamOwner::Item(symbol(map, item)?),
        owner @ (ParamOwner::Library(_) | ParamOwner::Placeholder(_)) => owner,
    };
    Ok(GenericParamId {
        owner,
        ..parameter.clone()
    })
}

fn trait_id(map: Map<'_>, trait_id: TraitId) -> Result<TraitId, Unmapped> {
    match trait_id {
        TraitId::User(item) => symbol(map, item).map(TraitId::User),
        TraitId::Std(_) => Ok(trait_id),
    }
}

fn associated(map: Map<'_>, associated: &AssociatedTypeId) -> Result<AssociatedTypeId, Unmapped> {
    match associated {
        AssociatedTypeId::User(item) => symbol(map, *item).map(AssociatedTypeId::User),
        AssociatedTypeId::Std(_) => Ok(associated.clone()),
    }
}

fn constant(map: Map<'_>, constant: &ConstArgument) -> Result<ConstArgument, Unmapped> {
    match constant {
        ConstArgument::Parameter(id) => parameter(map, id).map(ConstArgument::Parameter),
        ConstArgument::Value { value, ty: typed } => Ok(ConstArgument::Value {
            value: value.clone(),
            ty: typed.rekeyed(map)?,
        }),
        ConstArgument::Built { expression, key } => Ok(ConstArgument::Built {
            expression: Box::new(constants::expression(map, expression)?),
            key: constants::key(map, key)?,
        }),
    }
}

fn argument(map: Map<'_>, argument: &GenericArgument) -> Result<GenericArgument, Unmapped> {
    match argument {
        GenericArgument::Type(part) => part.rekeyed(map).map(GenericArgument::Type),
        GenericArgument::Const(value) => constant(map, value).map(GenericArgument::Const),
    }
}

fn arguments(
    map: Map<'_>,
    arguments: &[GenericArgument],
) -> Result<Vec<GenericArgument>, Unmapped> {
    arguments.iter().map(|given| argument(map, given)).collect()
}

fn length(map: Map<'_>, length: &ArrayLength) -> Result<ArrayLength, Unmapped> {
    match length {
        ArrayLength::Parameter(id) => parameter(map, id).map(ArrayLength::Parameter),
        ArrayLength::Constant(_) => Ok(length.clone()),
        ArrayLength::Computed(computed) => Ok(ArrayLength::Computed(ComputedLength {
            expression: Box::new(constants::expression(map, &computed.expression)?),
            key: constants::key(map, &computed.key)?,
        })),
    }
}

fn trait_ref(map: Map<'_>, trait_ref: &TraitRef) -> Result<TraitRef, Unmapped> {
    Ok(TraitRef {
        trait_id: trait_id(map, trait_ref.trait_id)?,
        self_ty: trait_ref.self_ty.rekeyed(map)?,
        arguments: arguments(map, &trait_ref.arguments)?,
    })
}

fn object(map: Map<'_>, object: &TraitObject) -> Result<TraitObject, Unmapped> {
    let associated_types = object
        .associated
        .iter()
        .map(|binding| {
            Ok(ObjectBinding {
                trait_id: trait_id(map, binding.trait_id)?,
                arguments: arguments(map, &binding.arguments)?,
                associated: associated(map, &binding.associated)?,
                ty: binding.ty.rekeyed(map)?,
            })
        })
        .collect::<Result<Vec<ObjectBinding>, Unmapped>>()?;
    Ok(TraitObject {
        trait_id: trait_id(map, object.trait_id)?,
        arguments: arguments(map, &object.arguments)?,
        associated: associated_types,
    })
}

fn host(map: Map<'_>, host: &HostType) -> Result<HostType, Unmapped> {
    let unmapped = Cell::new(None);
    let mut rekeyed = host.map_arguments(|argument| {
        argument.rekeyed(map).unwrap_or_else(|missing| {
            if unmapped.get().is_none() {
                unmapped.set(Some(missing));
            }
            argument.clone()
        })
    });
    if let Some(missing) = unmapped.get() {
        return Err(missing);
    }
    if let HostType::Swift(SwiftHostType::Structure { conforming, .. }) = &mut rekeyed {
        for protocol in conforming.iter_mut().flatten() {
            *protocol = symbol(map, *protocol)?;
        }
    }
    Ok(rekeyed)
}

impl Type {
    /// The type with each item it names, its constants' expressions and keys among them, named
    /// by the id `map` gives it: `Err` with the first part it has no name for.
    pub fn rekeyed(&self, map: Map<'_>) -> Result<Type, Unmapped> {
        Ok(match self {
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => self.clone(),
            Type::Parameter(id) => Type::Parameter(parameter(map, id)?),
            Type::Projection {
                trait_ref: projected,
                associated: member,
            } => Type::Projection {
                trait_ref: Box::new(trait_ref(map, projected)?),
                associated: associated(map, member)?,
            },
            Type::Reference { mutable, pointee } => Type::Reference {
                mutable: *mutable,
                pointee: ty(map, pointee)?,
            },
            Type::RawPointer { mutable, pointee } => Type::RawPointer {
                mutable: *mutable,
                pointee: ty(map, pointee)?,
            },
            Type::Tuple(parts) => Type::Tuple(tys(map, parts)?),
            Type::Array {
                element,
                length: count,
            } => Type::Array {
                element: ty(map, element)?,
                length: length(map, count)?,
            },
            Type::Slice(element) => Type::Slice(ty(map, element)?),
            Type::Function {
                params,
                output,
                captures,
                cloning,
                caller,
            } => Type::Function {
                params: tys(map, params)?,
                output: ty(map, output)?,
                captures: match captures {
                    Captures::Owned(owned) => Captures::Owned(tys(map, owned)?),
                    Captures::None | Captures::Pointer | Captures::Unknown => captures.clone(),
                },
                cloning: *cloning,
                caller: *caller,
            },
            Type::TraitObject(dynamic) => Type::TraitObject(Box::new(object(map, dynamic)?)),
            Type::Adt(item, parts, constants) => Type::Adt(
                symbol(map, *item)?,
                tys(map, parts)?,
                Box::new(
                    constants
                        .iter()
                        .map(|value| constant(map, value))
                        .collect::<Result<Vec<ConstArgument>, Unmapped>>()?,
                ),
            ),
            Type::Std(std_type, parts) => Type::Std(*std_type, tys(map, parts)?),
            Type::Host(platform) => Type::Host(Box::new(host(map, platform)?)),
        })
    }

    /// Each item the type names, as `rekeyed` reaches it, with repeats.
    pub fn named_items(&self) -> Result<Vec<SymbolId>, Unmapped> {
        let found = RefCell::new(Vec::new());
        self.rekeyed(&|item| {
            found.borrow_mut().push(item);
            Some(item)
        })?;
        Ok(found.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::Unmapped;
    use crate::call::{ComputedKey, ConstArgument, ConstKey};
    use crate::expression::{Expression, ExpressionKind, Literal};
    use crate::generics::GenericArgument;
    use crate::link::ItemPath;
    use crate::std_item::StdType;
    use crate::symbol::{CrateKey, SpanId, SymbolId};
    use crate::types::{ArrayLength, ComputedLength, IntType, Ty, Type, Tys};

    fn item(krate: u64, index: usize) -> SymbolId {
        SymbolId {
            krate: CrateKey(krate),
            index,
        }
    }

    fn boxed_reference(of: SymbolId) -> Type {
        Type::Std(
            StdType::Box,
            Tys::new(vec![Type::Reference {
                mutable: false,
                pointee: Ty::new(Type::Adt(of, Tys::new(vec![Type::Bool]), Box::default())),
            }]),
        )
    }

    /// The key of a constant computed in the item `of` at the type `of`.
    fn computed_in(of: SymbolId) -> ConstKey {
        ConstKey::Computed(ComputedKey {
            item: of,
            path: ItemPath("::size::{constant#0}".to_owned()),
            given: vec![Some(GenericArgument::Type(Type::Adt(
                of,
                Tys::empty(),
                Box::default(),
            )))],
        })
    }

    /// A constant `Size { cells: 4 }` of the item `of`, with a key that names `of`.
    fn size(of: SymbolId) -> (Box<Expression>, ConstKey) {
        let span = SpanId {
            krate: CrateKey(1),
            index: 0,
        };
        let cells = Expression {
            kind: ExpressionKind::Literal(Literal::Int {
                magnitude: 4,
                negative: false,
            }),
            ty: Type::Int(IntType::Usize),
            span,
        };
        let value = Expression {
            kind: ExpressionKind::Adt {
                symbol: of,
                variant: 0,
                destructor: None,
                fields: vec![(0, cells)],
                base: None,
                copied_base_fields: Vec::new(),
                bound_parts: Vec::new(),
                proofs: Vec::new(),
            },
            ty: Type::Adt(of, Tys::empty(), Box::default()),
            span,
        };
        (Box::new(value), computed_in(of))
    }

    fn built_and_computed(of: SymbolId) -> Type {
        let (expression, key) = size(of);
        let (computed, computed_key) = size(of);
        Type::Adt(
            of,
            Tys::new(vec![Type::Array {
                element: Ty::new(Type::Bool),
                length: ArrayLength::Computed(ComputedLength {
                    expression: computed,
                    key: computed_key,
                }),
            }]),
            Box::new(vec![ConstArgument::Built { expression, key }]),
        )
    }

    #[test]
    fn each_item_a_type_names_is_named_again() {
        let published = boxed_reference(item(1, 4));
        let rekeyed = published.rekeyed(&|named| (named == item(1, 4)).then_some(item(9, 2)));
        assert_eq!(rekeyed, Ok(boxed_reference(item(9, 2))));
        assert_eq!(published.named_items(), Ok(vec![item(1, 4)]));
    }

    #[test]
    fn an_item_no_id_stands_for_is_said() {
        let published = boxed_reference(item(1, 4));
        assert_eq!(
            published.rekeyed(&|_| None),
            Err(Unmapped::Item(item(1, 4)))
        );
    }

    #[test]
    fn a_built_constant_and_a_computed_length_are_named_again() {
        let published = built_and_computed(item(1, 4));
        let rekeyed = published.rekeyed(&|named| (named == item(1, 4)).then_some(item(9, 2)));
        let Ok(Type::Adt(_, parts, constants)) = &rekeyed else {
            panic!("the type is not named again: {rekeyed:?}");
        };
        let Some(ConstArgument::Built { expression, key }) = constants.first() else {
            panic!("no built constant: {constants:?}");
        };
        assert_eq!(key, &computed_in(item(9, 2)));
        assert_eq!(
            expression.ty,
            Type::Adt(item(9, 2), Tys::empty(), Box::default())
        );
        let Some(Type::Array {
            length: ArrayLength::Computed(computed),
            ..
        }) = parts.first()
        else {
            panic!("no computed length: {parts:?}");
        };
        assert_eq!(computed.key, computed_in(item(9, 2)));
        assert_eq!(
            computed.expression.ty,
            Type::Adt(item(9, 2), Tys::empty(), Box::default())
        );
        let named = published.named_items();
        assert!(named.is_ok_and(|items| items.iter().all(|found| *found == item(1, 4))));
    }

    #[test]
    fn a_constant_spelling_an_item_no_id_stands_for_is_said() {
        let published = built_and_computed(item(1, 4));
        let refused = published.rekeyed(&|named| (named != item(1, 4)).then_some(named));
        assert_eq!(refused, Err(Unmapped::Item(item(1, 4))));
    }
}
