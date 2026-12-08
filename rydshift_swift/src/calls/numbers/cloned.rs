//! The standard library's `From` that clones what it borrows: a vector, a boxed slice or a shared
//! slice of the elements of a slice or an array, each cloned by its `Clone` in order.

use rydshift_ir::call::Proof;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_sites::{CollectionsSite, LibrarySite};
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::{Type, Tys};

use crate::body::Lowering;
use crate::body::locations::std_location;
use crate::swift::{Argument, Expression as SwiftExpression};

impl Lowering<'_, '_> {
    /// `value`, a borrow `source` of a slice or an array, as `target`, which owns a clone of each
    /// element: a vector made as `to_vec` makes it, or a boxed or shared slice made as Rust's
    /// `clone_from_ref` and `from_iter_exact` make theirs. None where it is no such conversion.
    pub(super) fn cloning_conversion(
        &self,
        value: SwiftExpression,
        source: &Type,
        target: &Type,
        proofs: &[Proof],
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        if let Type::Std(StdType::Cow, parts) = source {
            return self.cow_conversion(value, parts, target, proofs, layouts, span);
        }
        let Type::Reference { mutable, pointee } = source else {
            return None;
        };
        let (Type::Slice(element) | Type::Array { element, .. }) = &**pointee else {
            return None;
        };
        let Type::Std(std_type @ (StdType::Vec | StdType::Box | StdType::Rc), held) = target else {
            return None;
        };
        let owns = if *std_type == StdType::Vec {
            held.first() == Some(element)
        } else {
            matches!(held.first(), Some(Type::Slice(owned)) if owned == element)
        };
        if !owns {
            return None;
        }
        // A `&mut` of a slice reads as the shared borrow of its elements, and of an array as the
        // array its reference holds.
        let elements = match (*mutable, &**pointee) {
            (false, _) => value,
            (true, Type::Slice(_)) => value.member("shared"),
            (true, _) => value.member("value"),
        };
        let Some(proof) = proofs.iter().find_map(Proof::conversion_clone) else {
            self.module.error(
                span,
                "rydshift: a conversion that clones without the `Clone` it clones by",
            );
            return Some(None);
        };
        let witness = match self.module.witness_type(proof, span) {
            Some(witness) => SwiftExpression::Metatype(witness),
            None => return Some(None),
        };
        Some(self.cloned_elements(elements, element, witness, target, layouts, span))
    }

    /// `value`, a `Cow` of a slice of `parts`, as `target`: the vector it owns, or one, or a boxed
    /// or shared slice, of a clone of each element it borrows.
    fn cow_conversion(
        &self,
        value: SwiftExpression,
        parts: &[Type],
        target: &Type,
        proofs: &[Proof],
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let (Some(Type::Slice(element)), Some(Type::Std(StdType::Vec, _))) =
            (parts.first(), parts.get(1))
        else {
            return None;
        };
        let Type::Std(std_type @ (StdType::Vec | StdType::Box | StdType::Rc), held) = target else {
            return None;
        };
        let owns = if *std_type == StdType::Vec {
            held.first() == Some(&**element)
        } else {
            matches!(held.first(), Some(Type::Slice(owned)) if owned == element)
        };
        if !owns {
            return None;
        }
        let Some(proof) = proofs.iter().find_map(Proof::conversion_clone) else {
            self.module.error(
                span,
                "rydshift: a conversion that clones without the `Clone` it clones by",
            );
            return Some(None);
        };
        Some(self.owned_cow(value, element, target, proof, layouts, span))
    }

    /// The `target` a `Cow` of a slice of `element`s converts to, by `proof`: a vector, or a boxed
    /// or shared slice.
    fn owned_cow(
        &self,
        value: SwiftExpression,
        element: &Type,
        target: &Type,
        proof: &Proof,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let witness = SwiftExpression::Metatype(self.module.witness_type(proof, span)?);
        let dropping = self.glue_drop(element, span)?;
        if matches!(target, Type::Std(StdType::Vec, _)) {
            let mut handed = vec![witness, self.vec_growth(layouts, span)?];
            handed.extend(dropping);
            return Some(value.member("intoVec").call(handed).tried());
        }
        let site = if matches!(target, Type::Std(StdType::Box, _)) {
            StdPanicSite::Library(LibrarySite::BoxFromSliceElement)
        } else {
            StdPanicSite::Collections(CollectionsSite::ClonedIteratorElement)
        };
        let mut handed = vec![
            Argument {
                label: None,
                value: witness,
            },
            Argument {
                label: Some("at".to_owned()),
                value: std_location(site),
            },
        ];
        handed.extend(dropping.map(|value| Argument { label: None, value }));
        let elements = value.member("intoElements").call_with(handed).tried();
        let ty = self.module.swift_type(target, Some(span))?;
        Some(SwiftExpression::TypeName(ty).call(vec![elements]))
    }

    /// `target`, a vector or a boxed or shared slice of `element`s, made of a clone of each of
    /// `elements` by `witness`.
    fn cloned_elements(
        &self,
        elements: SwiftExpression,
        element: &Type,
        witness: SwiftExpression,
        target: &Type,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let dropping = self.glue_drop(element, span)?;
        let vector = SwiftExpression::TypeName(self.module.swift_type(
            &Type::Std(StdType::Vec, Tys::new(vec![element.clone()])),
            Some(span),
        )?);
        // A boxed slice clones as `CloneToUninit` of a slice does, and a shared one through the
        // `Cloned` iterator `from_iter_exact` is handed.
        let site = if matches!(target, Type::Std(StdType::Box, _)) {
            StdPanicSite::Library(LibrarySite::BoxFromSliceElement)
        } else if matches!(target, Type::Std(StdType::Rc, _)) {
            StdPanicSite::Collections(CollectionsSite::ClonedIteratorElement)
        } else {
            let growth = self.vec_growth(layouts, span)?;
            let mut handed = vec![elements, witness, growth];
            handed.extend(dropping);
            return Some(vector.member("cloned").call(handed).tried());
        };
        let mut handed = vec![
            Argument {
                label: None,
                value: elements,
            },
            Argument {
                label: None,
                value: witness,
            },
            Argument {
                label: Some("at".to_owned()),
                value: std_location(site),
            },
        ];
        handed.extend(dropping.map(|value| Argument { label: None, value }));
        let clones = vector.member("clonedElements").call_with(handed).tried();
        let ty = self.module.swift_type(target, Some(span))?;
        Some(SwiftExpression::TypeName(ty).call(vec![SwiftExpression::Whole(Box::new(clones))]))
    }
}
