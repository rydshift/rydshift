//! The parts a pattern binds by reference where the crate reads the addresses of references to
//! them: each lies in what the pattern matches, where the driver says
//! (`rydshift_ir::body::BoundPart`), and a reference made of its local is placed there.

use rydshift_ir::body::{BoundElement, BoundPart};
use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::{Pattern, ReferenceMutability};
use rydshift_ir::places::{
    Keeping, bound_parts, names_reference, parts_behind, place_root, scoped_value, temporary,
};
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::super::patterns::Matched;
use super::super::within::unsigned;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

impl<'ir> Lowering<'ir, '_> {
    /// Before `matched` is matched against `patterns`, declares where each part they bind by
    /// reference lies, where the crate reads that and Swift names what the part lies in. What it
    /// ran of `matched` to say so stands for it until `standing` is cut short.
    pub(crate) fn place_bound(
        &mut self,
        matched: &'ir Expression,
        patterns: &[&Pattern],
        out: &mut Vec<Statement>,
    ) {
        let scrutinee = matched;
        let matched = scoped_value(matched);
        let mut given = None;
        let mut made = None;
        for (part, pointee, _) in bound_parts(self.body, patterns.iter().copied()) {
            if !self.module.addressed_pointee(pointee) {
                continue;
            }
            // A reference only running `matched` gives is asked for once, before it is matched.
            if part.referred && !names_reference(matched) && given.is_none() {
                given = self.given_reference(scrutinee, out);
            }
            let lying = if let Some(element) = &part.element {
                let row = match &given {
                    Some(given) => Some(given.clone()),
                    None => self.row_source(matched, pointee, matched.span, out),
                };
                let layout = self.element_row(part.within.into(), element.align);
                row.zip(layout)
                    .map(|(row, layout)| element_address(row, element, layout))
            } else if let Some(given) = &given {
                Some(
                    Runtime::RawPointers
                        .value()
                        .member("placeAddress")
                        .call(vec![given.clone()]),
                )
            } else if !part.referred && temporary(matched) {
                // A value matched where it is made lies where nothing else does.
                if made.is_none()
                    && let Some(size) = self.within_size(part.within.into())
                {
                    let storage = Runtime::RawPointers
                        .value()
                        .member("storage")
                        .call(vec![size]);
                    made = Some(self.spill(storage, out));
                }
                made.clone()
            } else {
                self.bound_root_address(matched, &part)
            };
            let Some(lying) = lying else {
                // What the reference refers to is addressed for the part, where it is not yet.
                if part.referred
                    && part.element.is_none()
                    && let Type::Reference {
                        pointee: holder, ..
                    } = &matched.ty
                    && !self.module.addressed_pointee(holder)
                {
                    self.module
                        .context
                        .addresses
                        .borrow_mut()
                        .through(holder.as_ref().clone(), pointee.clone());
                }
                continue;
            };
            let Some(offset) = self.within_offset(part.within.into()) else {
                continue;
            };
            let lying = Runtime::RawPointers
                .value()
                .member("at")
                .call(vec![lying, offset]);
            self.declare_place(part.local, lying, out);
        }
    }

    /// Declares where what `local` refers to lies, `lying`, for what is made of the local.
    pub(crate) fn declare_place(
        &mut self,
        local: LocalId,
        lying: SwiftExpression,
        out: &mut Vec<Statement>,
    ) {
        let wanted = self
            .body
            .local(local)
            .map_or("bound", |declared| declared.name.as_str());
        let name = self.fresh(&format!("{wanted}Address"));
        out.push(Statement::Let {
            name: name.clone(),
            ty: Some(optional_place()),
            value: Some(lying),
        });
        self.know_place(local, name);
    }

    /// Says, as `pattern` goes through the reference `place` to a `pointee`, where each part it
    /// binds there lies, where the crate reads that.
    pub(crate) fn place_behind(
        &mut self,
        pattern: &Pattern,
        place: &SwiftExpression,
        mutability: ReferenceMutability,
        pointee: &Type,
        matched: &mut Matched,
    ) {
        for (part, bound) in parts_behind(self.body, pattern) {
            if !self.module.addressed_pointee(bound) {
                continue;
            }
            let kept = match mutability {
                ReferenceMutability::Mutable => {
                    matches!(pointee, Type::Slice(_)) || !mutable_reference_is_object(pointee)
                }
                ReferenceMutability::Shared => self.held_part(pointee),
            };
            let pointers = || Runtime::RawPointers.value();
            let lying = if !kept {
                None
            } else if let Some(element) = &part.element {
                self.element_row(part.within.into(), element.align)
                    .map(|layout| element_address(place.clone(), element, layout))
            } else {
                Some(pointers().member("placeAddress").call(vec![place.clone()]))
            };
            let Some((lying, offset)) = lying.zip(self.within_offset(part.within.into())) else {
                self.module
                    .context
                    .addresses
                    .borrow_mut()
                    .through(pointee.clone(), bound.clone());
                continue;
            };
            matched.places.push((
                part.local,
                pointers().member("at").call(vec![lying, offset]),
            ));
        }
    }

    /// `scrutinee`, a reference naming which again would run what gives it, as the `MutSlice` or the
    /// `MutRef` that keeps where what it refers to lies, which stands for it where it is matched.
    /// `None` where no reference to that keeps its place.
    fn given_reference(
        &mut self,
        scrutinee: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Reference { mutable, pointee } = &scrutinee.ty else {
            return None;
        };
        if let Type::Slice(element) = pointee.as_ref() {
            let row = self.row_source(scrutinee, element, scrutinee.span, out)?;
            let row = self.spill(row, out);
            let value = if *mutable {
                row.clone()
            } else {
                row.clone().member("shared")
            };
            self.stand(scrutinee, row.clone(), value);
            return Some(row);
        }
        if !self.module.addressed_pointee(pointee) {
            return None;
        }
        let kept = if *mutable {
            self.value(scrutinee, out)?
        } else {
            self.addressed(scrutinee, Keeping::Elsewhere, out)?
        };
        let kept = self.spill(kept, out);
        let value = if *mutable {
            kept.clone()
        } else {
            kept.clone().member("value")
        };
        self.stand(scrutinee, kept.clone(), value);
        Some(kept)
    }

    /// Where what `part` is measured from lies.
    fn bound_root_address(
        &self,
        matched: &'ir Expression,
        part: &BoundPart,
    ) -> Option<SwiftExpression> {
        if part.referred {
            self.referent_address(matched)
        } else {
            self.root_address(&place_root(matched)?.0)
        }
    }
}

/// Where `element` of `row`, whose elements lie as `layout` says, lies.
fn element_address(
    row: SwiftExpression,
    element: &BoundElement,
    layout: SwiftExpression,
) -> SwiftExpression {
    Runtime::RawPointers
        .value()
        .member("elementAddress")
        .call(vec![
            row.member("laidOut").call(vec![layout]),
            unsigned(element.index),
            SwiftExpression::Literal(Literal::Bool(element.from_end)),
        ])
}

/// `Swift.Optional<PlaceAddress>`.
pub(crate) fn optional_place() -> SwiftType {
    SwiftType::Named {
        path: vec!["Swift".to_owned(), "Optional".to_owned()],
        arguments: vec![Runtime::PlaceAddress.ty(Vec::new())],
    }
}
