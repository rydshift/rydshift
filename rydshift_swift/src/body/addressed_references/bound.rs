//! The parts a pattern binds by reference where the crate reads the addresses of references to
//! them: each lies in what the pattern matches, where the driver says
//! (`rydshift_ir::body::BoundPart`), and a reference made of its local is placed there.

use rydshift_ir::body::{BoundElement, BoundPart};
use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::places::{bound_parts, names_slice, place_root, scoped_value};
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::placed::bytes;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// Before `matched` is matched against `patterns`, declares where each part they bind by
    /// reference lies, where the crate reads that and Swift names what the part lies in.
    pub(crate) fn place_bound(
        &mut self,
        matched: &'ir Expression,
        patterns: &[&Pattern],
        out: &mut Vec<Statement>,
    ) {
        let matched = scoped_value(matched);
        for (part, pointee, _) in bound_parts(self.body, patterns.iter().copied()) {
            if !self.module.addressed_pointee(pointee) {
                continue;
            }
            let lying = if let Some(element) = &part.element {
                self.bound_element_address(matched, pointee, element, out)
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
            let wanted = self
                .body
                .local(part.local)
                .map_or("bound", |declared| declared.name.as_str());
            let name = self.fresh(&format!("{wanted}Address"));
            out.push(Statement::Let {
                name: name.clone(),
                ty: Some(SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![Runtime::PlaceAddress.ty(Vec::new())],
                }),
                value: Some(
                    Runtime::RawPointers
                        .value()
                        .member("at")
                        .call(vec![lying, bytes(part.within.offset)]),
                ),
            });
            self.know_place(part.local, name);
        }
    }

    /// Where `element` of the slice `matched` refers to lies, where naming that again runs
    /// nothing.
    fn bound_element_address(
        &mut self,
        matched: &'ir Expression,
        pointee: &Type,
        element: &BoundElement,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !names_slice(matched) {
            return None;
        }
        let row = self.row_source(matched, pointee, matched.span, out)?;
        let layout = Runtime::ElementRow
            .value()
            .call(vec![bytes(element.size), bytes(element.align)]);
        Some(
            Runtime::RawPointers
                .value()
                .member("elementAddress")
                .call(vec![
                    row.member("laidOut").call(vec![layout]),
                    bytes(element.index),
                    SwiftExpression::Literal(Literal::Bool(element.from_end)),
                ]),
        )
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
