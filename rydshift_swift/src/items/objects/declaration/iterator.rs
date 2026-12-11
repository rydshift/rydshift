//! The iterator view carried by an object with an `Iterator` supertrait, and the view of it the
//! object's namespace declares, by which the runtime's `IteratingObject` is the object's impl of
//! `Iterator` that generic code is handed.

use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Type};

use super::support::{IteratorClass, ObjectIterator, iterator_implementation};
use super::{Holder, param};
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::items::objects::ITERATOR_VIEW;
use crate::items::objects::shape::{
    Inherited, ObjectAssociated, ObjectMember, ObjectShape, inherited_object,
};
use crate::runtime::{Runtime, Viewed};
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Generic, Relation, Requirement, Statement,
    Type as SwiftType,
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

/// The impl of each iterator supertrait of `shape`'s trait, of the impl `witness` is of it: the
/// bound it is among the trait's bounds.
fn iterator_bound(
    shape: &ObjectShape<'_>,
    witness: &SwiftType,
    trait_id: StdTrait,
) -> Option<SwiftType> {
    shape
        .supertraits
        .iter()
        .find(|supertrait| {
            matches!(supertrait.inherited, Inherited::Iterator)
                && supertrait.trait_id() == TraitId::Std(trait_id)
        })
        .map(|supertrait| witness.clone().member(&supertrait.witness, Vec::new()))
}

/// How the value of an object of `shape`'s trait is stepped, by the impl `witness`: from the back
/// and by its length where its trait has those supertraits too. Both at once need the conformer
/// to say their impls of `Iterator` are one (`exact_iterator_requirement`).
pub(super) fn iterator_class(
    shape: &ObjectShape<'_>,
    witness: &SwiftType,
) -> Option<IteratorClass> {
    let back = iterator_bound(shape, witness, StdTrait::DoubleEndedIterator);
    let exact = iterator_bound(shape, witness, StdTrait::ExactSizeIterator);
    Some(match (back, exact) {
        (Some(back), Some(exact)) => IteratorClass::BackExact(back, exact),
        (Some(back), None) => IteratorClass::Back(back),
        (None, Some(exact)) => IteratorClass::Exact(exact),
        (None, None) => IteratorClass::Plain(iterator_bound(shape, witness, StdTrait::Iterator)?),
    })
}

fn conformer_members(
    shape: &ObjectShape<'_>,
    holder: Holder,
    witness: &SwiftType,
    members: &mut Vec<Declaration>,
) -> Option<()> {
    let item = item(shape)?;
    let class = iterator_class(shape, witness)?;
    for made_iterator in ObjectIterator::ALL {
        members.push(Declaration::Function(iterator_implementation(
            made_iterator,
            holder,
            &class,
            &item.name,
        )));
    }
    Some(())
}

impl SwiftCodegen<'_> {
    /// The trait whose iterator supertraits step the value of an object of `shape`'s trait, and
    /// the impl of it `witness`, the impl of `shape`'s trait, stands on: the first with any, its
    /// supertraits in order and those of the crate's before the ones after them. Both the
    /// conformer's iterator and what the conformer requires of its impl are of it.
    pub(super) fn iterator_source(
        &self,
        shape: &ObjectShape<'_>,
        witness: &SwiftType,
    ) -> Option<(SymbolId, SwiftType)> {
        for supertrait in &shape.supertraits {
            match supertrait.inherited {
                Inherited::Iterator => return Some((shape.symbol, witness.clone())),
                Inherited::User(symbol) => {
                    let inherited = self.object_shape(symbol).ok()?;
                    let inherited_witness = witness.clone().member(&supertrait.witness, Vec::new());
                    if let Some(found) = self.iterator_source(&inherited, &inherited_witness) {
                        return Some(found);
                    }
                }
                // A supertrait the object views the value as steps it through its own object.
                Inherited::Any
                | Inherited::Error
                | Inherited::Standard(_)
                | Inherited::Held
                | Inherited::Viewed(_) => {}
            }
        }
        None
    }

    /// Where the iterator source steps the value both from the back and by its length, that the
    /// impls of `Iterator` those two impls stand on are one, as the conformer says of its generic.
    pub(super) fn exact_iterator_requirement(
        &self,
        shape: &ObjectShape<'_>,
        witness: &SwiftType,
    ) -> Option<Requirement> {
        let (symbol, source_witness) = self.iterator_source(shape, witness)?;
        let source = self.object_shape(symbol).ok()?;
        let IteratorClass::BackExact(back, exact) = iterator_class(&source, &source_witness)?
        else {
            return None;
        };
        Some(Requirement {
            left: back.member("Bound0", Vec::new()),
            relation: Relation::Same,
            right: exact.member("Bound0", Vec::new()),
        })
    }

    /// The iterator members of a conformer of `holder` of an object of `shape`'s trait, of the
    /// impl `witness`, by the iterator source.
    pub(super) fn iterator_members(
        &self,
        shape: &ObjectShape<'_>,
        holder: Holder,
        witness: &SwiftType,
        members: &mut Vec<Declaration>,
    ) -> Option<()> {
        let Some((symbol, source_witness)) = self.iterator_source(shape, witness) else {
            return Some(());
        };
        let source = self.object_shape(symbol).ok()?;
        conformer_members(&source, holder, &source_witness, members)
    }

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
                // A supertrait the object views the value as steps it through its own object.
                Inherited::Any
                | Inherited::Error
                | Inherited::Standard(_)
                | Inherited::Held
                | Inherited::Viewed(_) => {}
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
