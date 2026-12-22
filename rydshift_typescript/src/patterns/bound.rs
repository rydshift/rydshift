//! The parts a pattern binds by reference where the crate reads the addresses of references to
//! them: each lies in what the pattern matches, where the driver says
//! (`rydshift_ir::body::BoundPart`), and a reference made of its local is placed there.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::{BoundElement, BoundPart};
use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::places::{bound_parts, names_slice, place_root, scoped_value};
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::within::Within;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// Before `matched` is matched against `patterns`, declares where each part they bind by
    /// reference lies, where the crate reads that and what the part lies in can be named.
    pub(crate) fn place_bound<'pattern>(
        &self,
        matched: &Expression,
        patterns: impl Iterator<Item = &'pattern Pattern>,
    ) {
        let Some(body) = self.body.get() else {
            return;
        };
        let matched = scoped_value(matched);
        for (part, pointee, _) in bound_parts(body, patterns) {
            if self.lent_part(pointee, matched.span).is_none() {
                continue;
            }
            let lying = if let Some(element) = &part.element {
                self.bound_element_address(matched, element)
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
                    && !self.addressed_pointee(holder)
                {
                    self.addresses
                        .borrow_mut()
                        .through(holder.as_ref().clone(), pointee.clone());
                }
                continue;
            };
            let wanted = body
                .local(part.local)
                .map_or_else(|| "bound".to_owned(), |declared| value_case(&declared.name));
            let name = self.temp(&format!("{wanted}Address"));
            let lying = self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "at"),
                [lying, self.js.bigint(&part.within.offset.to_string())],
            );
            self.push(self.js.let_decl(&name, None, Some(lying), true));
            self.know_place(part.local, name);
        }
    }

    /// Where `element` of the slice `matched` refers to lies, where naming that again runs
    /// nothing.
    fn bound_element_address(
        &self,
        matched: &Expression,
        element: &BoundElement,
    ) -> Option<JsExpression<'a>> {
        if !names_slice(matched) {
            return None;
        }
        let bigint = |value: u64| self.js.bigint(&value.to_string());
        let index = self
            .js
            .number(crate::index_number(usize::try_from(element.index).ok()?));
        Some(
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "elementAddress"),
                [
                    self.compile_expr(matched),
                    index,
                    self.js.bool(element.from_end),
                    bigint(element.size),
                    bigint(element.align),
                ]
                .into_iter()
                .chain(self.array_lying(matched)),
            ),
        )
    }

    /// Where what `part` is measured from lies.
    fn bound_root_address(
        &self,
        matched: &Expression,
        part: &BoundPart,
    ) -> Option<JsExpression<'a>> {
        if part.referred {
            self.referent_address(matched)
        } else {
            self.named_root(&place_root(matched)?.0, Some(Within::Laid(part.within)))
        }
    }

    /// `made`, what a pattern binds to `local` by reference: the `Ref` of a value held by value,
    /// or an object, each placed where the part lies where that is known.
    pub(super) fn bound_reference(
        &self,
        made: JsExpression<'a>,
        local: LocalId,
        pointee: &Type,
        mutable: bool,
    ) -> JsExpression<'a> {
        let by_value = self.addressed_pointee(pointee);
        // A shared reference to a value held by value is held as the value, and placed where one
        // is made of it (`compile_addressed`).
        if by_value && !mutable {
            return made;
        }
        let Some(lying) = self.known_place(local) else {
            return made;
        };
        let member = if by_value { "placed" } else { "placedPart" };
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, member),
            [made, lying],
        )
    }
}
