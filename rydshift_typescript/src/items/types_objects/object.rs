//! An object of the types of a bound, as the code that names it holds one.

use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

/// The types of a bound: a `Types` interface, whole or as the members it is read by.
#[derive(Clone, Debug)]
pub(crate) enum TypesObject {
    /// One a type names: a parameter, or an impl's interface, read through the nested pairs at
    /// `path` in turn.
    Named { base: TypesBase, path: Vec<usize> },
    /// One the scope holds member by member: the projections of a parameter its own type
    /// parameters stand for, and the objects of its nested pairs.
    Fields {
        projections: Vec<TypeValue>,
        nested: Vec<TypesObject>,
    },
}

/// What a named object of types is.
#[derive(Clone, Debug)]
pub(crate) enum TypesBase {
    /// A type parameter of the item being written that holds a `Types` whole.
    Parameter(String),
    /// A type parameter of the item being written that holds a bound's `Nested`, the nested pairs
    /// alone, whose own object the scope holds member by member, with how many it holds.
    Nested(String, usize),
    /// The interface of what an impl gives, at the impl's type parameters and the objects of the
    /// types of its bounds that have parameters of their own (`impl_interface_arguments`).
    Impl {
        symbol: SymbolId,
        arguments: Vec<TypesArgument>,
    },
}

/// An argument of an impl's interface.
#[derive(Clone, Debug)]
pub(crate) enum TypesArgument {
    Type(Type),
    Object(TypesObject),
}

/// A projection an object of types holds.
#[derive(Clone, Debug)]
pub(crate) enum TypeValue {
    /// A type the scope writes: a parameter that stands for the projection, or what it is fixed as.
    Type(Type),
    /// The member at the index of a named object.
    Member(Box<TypesObject>, usize),
}

impl TypesObject {
    /// The projection at `index` among those of the bound's trait.
    pub(crate) fn projection(&self, index: usize) -> Option<TypeValue> {
        match self {
            Self::Named { .. } => Some(TypeValue::Member(Box::new(self.clone()), index)),
            Self::Fields { projections, .. } => projections.get(index).cloned(),
        }
    }

    /// The object of the types of the nested pair at `index` among those of the bound's trait.
    pub(crate) fn nested(&self, index: usize) -> Option<TypesObject> {
        match self {
            Self::Named { base, path } => {
                let mut path = path.clone();
                path.push(index);
                Some(Self::Named {
                    base: base.clone(),
                    path,
                })
            }
            Self::Fields { nested, .. } => nested.get(index).cloned(),
        }
    }

    /// The parameter of nested types this object's nested objects are the members of, each in
    /// its place: a scope's object of a bound, whose nested pairs its parameter holds.
    pub(crate) fn nested_parameter(&self) -> Option<&str> {
        let Self::Fields { nested, .. } = self else {
            return None;
        };
        let Some(Self::Named {
            base: TypesBase::Nested(name, count),
            ..
        }) = nested.first()
        else {
            return None;
        };
        let whole = nested.len() == *count
            && nested.iter().enumerate().all(|(index, object)| {
                matches!(object, Self::Named { base: TypesBase::Nested(other, _), path }
                    if other == name && path.as_slice() == [index])
            });
        whole.then_some(name.as_str())
    }
}
