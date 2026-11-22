//! The iterator view carried by an object with an `Iterator` supertrait, and the view of it the
//! object's namespace declares, by which the runtime's `IteratingObject` is the object's impl of
//! `Iterator` that generic code is handed.

use std::collections::BTreeSet;

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Type};

use super::support::{ObjectIterator, iterator_implementation};
use super::{Holder, param};
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::objects::ITERATOR_VIEW;
use crate::items::objects::shape::{
    Inherited, ObjectAssociated, ObjectMember, ObjectShape, inherited_object,
};
use crate::runtime::{Runtime, Viewed};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Statement, Type as SwiftType,
};

/// What the runtime's view protocol names the type the iterator yields.
const ITEM: &str = "Item";

pub(super) fn item<'shape>(shape: &'shape ObjectShape<'_>) -> Option<&'shape ObjectAssociated> {
    shape.associated.iter().find(|associated| {
        matches!(
            associated.id,
            ObjectMember::Associated(AssociatedTypeId::Std(StdAssociatedType::Item))
        )
    })
}

pub(super) fn conformer_members(
    shape: &ObjectShape<'_>,
    holder: Holder,
    witness: SwiftType,
    seen: &mut BTreeSet<String>,
    members: &mut Vec<Declaration>,
) -> Option<()> {
    if !seen.insert("borrowedIterator".to_owned()) {
        return Some(());
    }
    let item = item(shape)?;
    for made_iterator in ObjectIterator::ALL {
        members.push(Declaration::Function(iterator_implementation(
            made_iterator,
            holder,
            witness.clone(),
            &item.name,
        )));
    }
    Some(())
}

impl SwiftCodegen<'_> {
    /// What the `Iterator` that `shape`'s trait has as a supertrait, directly or through
    /// supertraits of the crate's, yields, for `object`, an object of the trait: none where it has
    /// no such supertrait.
    pub(crate) fn object_iterator_item(
        &self,
        shape: &ObjectShape<'_>,
        object: &TraitObject,
        place: SpanId,
    ) -> Option<Option<Type>> {
        let trait_item = self.context.index.trait_item(shape.symbol)?;
        for supertrait in &shape.supertraits {
            match supertrait.inherited {
                Inherited::Iterator => {
                    let Some(item) = item(shape).and_then(|item| item.fixed(object)) else {
                        self.error(
                            place,
                            "rydshift: a trait object of an iterator trait without its item",
                        );
                        return None;
                    };
                    return Some(Some(item.clone()));
                }
                Inherited::User(symbol) => {
                    let inherited_shape = self.object_shape_at(symbol, Some(place))?;
                    let inherited_trait = self.context.index.trait_item(symbol)?;
                    let inherited = inherited_object(
                        shape,
                        object,
                        &inherited_shape,
                        &supertrait.trait_ref,
                        &trait_item.generics.projections,
                        &inherited_trait.generics.projections,
                    );
                    if let Some(item) =
                        self.object_iterator_item(&inherited_shape, &inherited, place)?
                    {
                        return Some(Some(item));
                    }
                }
                Inherited::Any | Inherited::Error | Inherited::Standard(_) => {}
            }
        }
        Some(None)
    }

    /// The view of an object of `shape`, `object` of `opened`, as the iterator it steps, where its
    /// trait has `Iterator` as a supertrait: generic at the types the object fixes, as its
    /// formatting witnesses are. It reaches the value's own methods, as a vtable does.
    pub(super) fn iterator_view(
        &self,
        shape: &ObjectShape<'_>,
        object: &SwiftType,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<Option<Declaration>> {
        let Some(item) = self.object_iterator_item(shape, opened, place)? else {
            return Some(None);
        };
        let made = |name: &str, member: ObjectIterator| {
            Declaration::Function(SwiftFunction {
                name: name.to_owned(),
                is_static: true,
                generics: Vec::new(),
                params: vec![param("object", object.clone())],
                throws: None,
                output: Runtime::Iter.ty(vec![SwiftType::named(ITEM, &[])]),
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    Expression::name("object")
                        .member(member.member())
                        .call(Vec::new()),
                ))]),
            })
        };
        let mut members = vec![Declaration::TypeAlias {
            name: VALUE.to_owned(),
            ty: object.clone(),
        }];
        // A generic of the object's own item is the view's item itself.
        if !matches!(&item, Type::Parameter(parameter) if parameter.name == ITEM) {
            members.push(Declaration::TypeAlias {
                name: ITEM.to_owned(),
                ty: self.swift_type(&item, Some(place))?,
            });
        }
        members.push(made("held", ObjectIterator::Held));
        members.push(made("owning", ObjectIterator::Owning));
        Some(Some(Declaration::Witness {
            name: ITERATOR_VIEW.to_owned(),
            generics: shape
                .associated
                .iter()
                .map(|associated| Generic {
                    name: associated.name.clone(),
                    conforms: None,
                })
                .collect(),
            conforms: vec![Runtime::Viewed(Viewed::IteratorObjectView).ty(Vec::new())],
            requirements: Vec::new(),
            members,
        }))
    }
}
