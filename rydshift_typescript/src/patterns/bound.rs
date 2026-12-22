//! The parts a pattern binds by reference where the crate reads the addresses of references to
//! them: each lies in what the pattern matches, where the driver says
//! (`rydshift_ir::body::BoundPart`), and a reference made of its local is placed there.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::body::{BoundElement, BoundPart};
use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::places::{
    Keeping, PlaceRoot, bound_parts, names_reference, parts_behind, place_root, scoped_value,
    temporary,
};
use rydshift_ir::symbol::LocalId;
use rydshift_ir::types::{Ty, Type};

use super::super::TsCodegen;
use super::super::calls::placed_lends::Held;
use super::super::names::value_case;
use super::super::place::PatternPlace;
use super::super::runtime::RuntimeValue;
use super::super::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// What `patterns` are matched against, where `scrutinee` is, once where each part they bind by
    /// reference lies is declared.
    pub(crate) fn matched_place<'pattern>(
        &self,
        scrutinee: &Expression,
        patterns: impl Iterator<Item = &'pattern Pattern>,
    ) -> PatternPlace {
        self.place_bound(scrutinee, patterns)
            .unwrap_or_else(|| PatternPlace::of_scrutinee(self, scrutinee))
    }

    /// Before `scrutinee` is matched against `patterns`, declares where each part they bind by
    /// reference lies, where the crate reads that and what the part lies in can be named. Gives
    /// what `scrutinee` is held in where saying so ran it.
    pub(super) fn place_bound<'pattern>(
        &self,
        scrutinee: &Expression,
        patterns: impl Iterator<Item = &'pattern Pattern>,
    ) -> Option<PatternPlace> {
        let body = self.body.get()?;
        let matched = scoped_value(scrutinee);
        let mut given: Option<String> = None;
        let mut made: Option<String> = None;
        for (part, pointee, _) in bound_parts(body, patterns) {
            let Some(held) = self.lent_part(pointee, matched.span) else {
                continue;
            };
            // A reference only running `matched` gives is asked for once, before it is matched.
            if part.referred && !names_reference(matched) && given.is_none() {
                given = self.given_reference(scrutinee);
            }
            let lying = if let Some(element) = &part.element {
                self.views_slice(&matched.ty, pointee);
                self.bound_element_address(matched, given.as_deref(), &part, element)
            } else if let Some(given) = &given {
                self.given_address(given, &matched.ty, &part)
            } else if !part.referred && temporary(matched) {
                // A value matched where it is made lies where nothing else does.
                if made.is_none()
                    && let Some(size) = self.within_size(part.within.into())
                {
                    let name = self.temp("madeAddress");
                    let storage = self
                        .js
                        .call(self.runtime_member(RuntimeValue::Ptr, "storage"), [size]);
                    self.push(self.js.let_decl(&name, None, Some(storage), true));
                    made = Some(name);
                }
                made.as_ref().map(|storage| self.js.ident(storage))
            } else {
                self.bound_root_address(matched, &part)
            };
            let Some(lying) = lying else {
                if held == Held::Object {
                    self.unplaced(pointee, matched.span);
                }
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
            let Some(offset) = self.within_offset(part.within.into()) else {
                continue;
            };
            let wanted = body
                .local(part.local)
                .map_or_else(|| "bound".to_owned(), |declared| value_case(&declared.name));
            let name = self.temp(&format!("{wanted}Address"));
            let lying = self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "at"),
                [lying, offset],
            );
            self.push(self.js.let_decl(&name, None, Some(lying), true));
            self.know_place(part.local, name);
        }
        given.map(PatternPlace::Local)
    }

    /// What says, as `pattern` goes through the reference at `reference` to a `pointee`, where each
    /// part it binds there lies, where the crate reads that: each a condition that holds.
    pub(super) fn place_behind(
        &self,
        pattern: &Pattern,
        pointee: &Type,
        reference: &PatternPlace,
    ) -> Vec<JsExpression<'a>> {
        let Some(body) = self.body.get() else {
            return Vec::new();
        };
        let mut placed = Vec::new();
        if let (Pattern::Slice { rest: Some(_), .. }, Type::Slice(element)) = (pattern, pointee)
            && self.places_item(element)
        {
            let reference = Type::Reference {
                mutable: false,
                pointee: Ty::new(pointee.clone()),
            };
            self.views_slice(&reference, element);
        }
        for (part, bound) in parts_behind(body, pattern) {
            let Some(declared) = body.local(part.local) else {
                continue;
            };
            if self.lent_part(bound, declared.span).is_none() {
                continue;
            }
            let reference_type = Type::Reference {
                mutable: false,
                pointee: Ty::new(pointee.clone()),
            };
            // A reference held as the value it refers to keeps no place of it.
            let valued = matches!(reference, PatternPlace::Valued(_))
                || self.held_by_value(pointee)
                    && !matches!(pointee, Type::Slice(_))
                    && !self.addressed_pointee(pointee);
            let lying = if valued {
                None
            } else if let Some(element) = &part.element {
                self.views_slice(&reference_type, bound);
                self.element_address_in(reference.read(self), None, &part, element)
            } else {
                self.referred_address(reference.read(self), pointee, &part)
            };
            let lying = lying.zip(self.within_offset(part.within.into()));
            let Some((lying, offset)) = lying else {
                self.addresses
                    .borrow_mut()
                    .through(pointee.clone(), bound.clone());
                if !self.held_by_value(bound) {
                    self.unplaced(bound, declared.span);
                }
                continue;
            };
            let name = self.behind_name(part.local, &value_case(&declared.name));
            let lying = self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "at"),
                [lying, offset],
            );
            placed.push(self.js.sequence([
                self.js.assign(self.js.target_ident(&name), lying),
                self.js.bool(true),
            ]));
            self.know_place(part.local, name);
        }
        placed
    }

    /// The name of the variable that says where what `local`, called `wanted`, refers to lies, which
    /// the alternatives of an or-pattern share: the one that matches sets it.
    fn behind_name(&self, local: LocalId, wanted: &str) -> String {
        let shared = self
            .shared_places
            .borrow()
            .as_ref()
            .and_then(|shared| shared.get(&local).cloned());
        if let Some(shared) = shared {
            return shared;
        }
        let name = self.temp(&format!("{wanted}Address"));
        self.push(self.js.let_decl(
            &name,
            Some(self.runtime_type(RuntimeType::PlaceAddress)),
            None,
            false,
        ));
        if let Some(shared) = self.shared_places.borrow_mut().as_mut() {
            shared.insert(local, name.clone());
        }
        name
    }

    /// The name of what `scrutinee`, a reference naming which again would run what gives it, gives,
    /// held as a reference of its type is. `None` where it keeps no place of what it refers to.
    fn given_reference(&self, scrutinee: &Expression) -> Option<String> {
        let Type::Reference { mutable, pointee } = &scrutinee.ty else {
            return None;
        };
        let value = if matches!(**pointee, Type::Slice(_)) || !self.held_by_value(pointee) {
            self.compile_expr(scrutinee)
        } else if !self.addressed_pointee(pointee) {
            return None;
        } else if *mutable {
            self.compile_expr(scrutinee)
        } else {
            self.compile_addressed(scrutinee, Keeping::Elsewhere)
        };
        let name = self.temp("given");
        self.push(self.js.let_decl(&name, None, Some(value), true));
        Some(name)
    }

    /// Where what `part` is measured from lies, which `given`, a reference of type `reference`,
    /// refers to.
    fn given_address(
        &self,
        given: &str,
        reference: &Type,
        part: &BoundPart,
    ) -> Option<JsExpression<'a>> {
        let Type::Reference { pointee, .. } = reference else {
            return None;
        };
        self.referred_address(self.js.ident(given), pointee, part)
    }

    /// Where the `pointee` that `reference`, the `Ref` of a value held by value or an object, refers
    /// to lies, which `part` is measured from.
    fn referred_address(
        &self,
        reference: JsExpression<'a>,
        pointee: &Type,
        part: &BoundPart,
    ) -> Option<JsExpression<'a>> {
        Some(if self.held_by_value(pointee) {
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "placeOf"),
                [reference],
            )
        } else {
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "objectPlace"),
                [reference, self.within_size(part.within.into())?],
            )
        })
    }

    /// Where `element` of the slice `matched` refers to, which `given` holds where it was run, lies.
    fn bound_element_address(
        &self,
        matched: &Expression,
        given: Option<&str>,
        part: &BoundPart,
        element: &BoundElement,
    ) -> Option<JsExpression<'a>> {
        let (row, lying) = match given {
            Some(given) => (self.js.ident(given), None),
            None => (self.compile_expr(matched), self.array_lying(matched)),
        };
        self.element_address_in(row, lying, part, element)
    }

    /// Where `element` of `row`, which lies at `lying` where a variable holds it, lies.
    fn element_address_in(
        &self,
        row: JsExpression<'a>,
        lying: Option<JsExpression<'a>>,
        part: &BoundPart,
        element: &BoundElement,
    ) -> Option<JsExpression<'a>> {
        let [size, align] = self.element_layout(part.within.into(), element.align)?;
        let index = self
            .js
            .number(crate::index_number(usize::try_from(element.index).ok()?));
        Some(
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "elementAddress"),
                [row, index, self.js.bool(element.from_end), size, align]
                    .into_iter()
                    .chain(lying),
            ),
        )
    }

    /// A part of the slice `reference` refers to is bound, one of its elements of type `element`:
    /// each part of such a slice is a view of it, which one made otherwise is a copy of.
    pub(crate) fn views_slice(&self, reference: &Type, element: &Type) {
        if let Type::Reference { pointee, .. } = reference
            && matches!(**pointee, Type::Slice(_))
            && !self.addressed.own().holds(pointee)
        {
            self.addresses
                .borrow_mut()
                .through(pointee.as_ref().clone(), element.clone());
        }
    }

    /// Where what `part` is measured from lies.
    fn bound_root_address(
        &self,
        matched: &Expression,
        part: &BoundPart,
    ) -> Option<JsExpression<'a>> {
        if part.referred {
            self.referent_address(matched).or_else(|| {
                self.named_root(&PlaceRoot::Referred(matched), Some(part.within.into()))
            })
        } else {
            self.named_root(&place_root(matched)?.0, Some(part.within.into()))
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
