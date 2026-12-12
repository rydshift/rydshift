//! What a trait object declares of each supertrait of the crate's whose protocol its own does not
//! refine, as one refined already at other arguments (`Inherited::Viewed`): the protocol's
//! requirement that gives the supertrait's object over the same value, and each conformer's
//! implementation of it, a conformer of the supertrait's at the impl of it the value's impl stands
//! on. It drops the value as the object does, where it is upcast from an owning one.

use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::TraitObject;

use super::super::layout::LAYOUT_FIELD;
use super::placed::{PLACE_ADDRESS, PLACED};
use super::support::mutable_box_reference;
use super::{Conformer, GLUE, Holder, VALUE_FIELD, witness_value};
use crate::SwiftCodegen;
use crate::items::objects::shape::{ObjectShape, ObjectSupertrait, inherited_object};
use crate::items::objects::standard_kinds::Standard;
use crate::items::objects::viewed::viewed_requirement;
use crate::swift::{Expression, Function as SwiftFunction, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// The object of `supertrait`, of the trait `symbol`, at the types `opened`, an object of
    /// `shape`'s trait, fixes.
    fn viewed_object(
        &self,
        shape: &ObjectShape<'_>,
        supertrait: &ObjectSupertrait,
        symbol: SymbolId,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<TraitObject> {
        let inherited = self.object_shape_at(symbol, Some(place))?;
        Some(inherited_object(
            shape,
            opened,
            &inherited,
            &supertrait.trait_ref,
            &self
                .context
                .index
                .trait_item(shape.symbol)?
                .generics
                .projections,
            &self.context.index.trait_item(symbol)?.generics.projections,
        ))
    }

    /// The object protocol's requirement that gives the object of `supertrait`, of the trait
    /// `symbol`, over the value an object `opened` of `shape`'s trait was made of.
    pub(super) fn viewed_user_requirement(
        &self,
        shape: &ObjectShape<'_>,
        supertrait: &ObjectSupertrait,
        symbol: SymbolId,
        opened: &TraitObject,
        place: SpanId,
    ) -> Option<SwiftFunction> {
        let trait_name = self.object_trait_name(shape.symbol)?;
        let object = self.viewed_object(shape, supertrait, symbol, opened, place)?;
        Some(SwiftFunction {
            name: viewed_requirement(&trait_name, &supertrait.witness),
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: None,
            output: self.object_type_of(&object, Some(place))?,
            requirements: Vec::new(),
            body: None,
        })
    }

    /// The implementation `conformer` declares of that requirement: the supertrait's conformer
    /// of the same holding, at `witness`, the impl of the supertrait the value's impl stands on,
    /// over the value it holds, with its layout and its glue.
    pub(super) fn viewed_user_implementation(
        &self,
        shape: &ObjectShape<'_>,
        supertrait: &ObjectSupertrait,
        symbol: SymbolId,
        conformer: &Conformer<'_>,
        witness: SwiftType,
    ) -> Option<SwiftFunction> {
        let place = conformer.place;
        let inherited = self.object_shape_at(symbol, Some(place))?;
        // A conformer generic at more than the impl names what only its maker knows.
        if self
            .reached_standards(
                &inherited,
                &super::witness::generics::owner_opened(&inherited),
                place,
            )?
            .iter()
            .any(|reached| reached.standard == Standard::PartialOrd)
        {
            return self.unsupported(
                Some(place),
                "a supertrait reached at other arguments than another of the same trait, whose trait has `PartialOrd` as a supertrait",
            );
        }
        let mut function =
            self.viewed_user_requirement(shape, supertrait, symbol, conformer.opened, place)?;
        let value = Expression::SelfValue.member(VALUE_FIELD);
        let (holding, held) = match conformer.holder {
            // A box is viewed in its place, which the view writes back to.
            Holder::Boxed => ("Placed", mutable_box_reference(witness_value(&witness))),
            Holder::Placed => ("Placed", value),
            Holder::Lent => ("Lent", value),
        };
        let made = self
            .object_namespace_type(symbol, Some(place))?
            .member(holding, vec![witness]);
        function.body = Some(vec![Statement::Return(Some(
            Expression::TypeName(made)
                .call(vec![
                    held,
                    Expression::SelfValue.member(LAYOUT_FIELD),
                    Expression::SelfValue.member(GLUE),
                ])
                .member(PLACED)
                .call_labelled("at", Expression::SelfValue.member(PLACE_ADDRESS)),
        ))]);
        Some(function)
    }
}
