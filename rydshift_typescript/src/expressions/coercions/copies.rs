//! What a worker's message can hold that is made at a place: a trait object, whose place
//! registers, under a key its vtables carry, the codec of the value it is made of and what makes
//! its vtable; and a closure made a function pointer, which the module hoists and registers. The
//! module runs each registration before anything of it does.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use oxc_span::SPAN;
use rydshift_ir::call::TraitId;
use rydshift_ir::coercion::ObjectCopy;
use rydshift_ir::host::web::workers::ValueInstances;
use rydshift_ir::island::payloads::IslandPayload;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::super::super::TsCodegen;
use super::super::super::host::functions::plain_function;
use super::super::super::runtime::island::IslandMember;
use super::MadeObject;

/// The key of what is made at `span`, the same on every side.
pub(crate) fn place_key(span: SpanId) -> String {
    format!("{}:{}", span.krate.0, span.index)
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// The instances the generic function being written registers the values it makes for,
    /// where a worker's message may hold one.
    pub(crate) fn value_instances_here(&self) -> Option<&'ir ValueInstances> {
        let item = self.item.get()?;
        self.krate
            .value_instances
            .iter()
            .find(|values| values.function == item)
    }

    /// The value `make` makes at `span` in generic code, of type `ty`: the one registered under
    /// the key of the place and of the instance the code runs as, made and registered the first
    /// time, so every evaluation of one instance gives the same function.
    pub(crate) fn instance_value(
        &self,
        values: &ValueInstances,
        span: SpanId,
        ty: &Type,
        make: impl FnOnce() -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let mut made = None;
        let mut body = self.collect(|| made = Some(make()));
        body.push(js.ret(made));
        let key = js.binary(
            js.string(&format!("{}:", place_key(span))),
            BinaryOperator::Addition,
            self.instance_place_key(values.keyed_by, &values.consts, span),
        );
        let registered = js.call(
            self.island_member(IslandMember::InstanceValue),
            [key, js.arrow(Vec::new(), None, body)],
        );
        // The registry holds any function, which is this value's type.
        JsExpression::new_ts_as_expression(
            SPAN,
            JsExpression::new_ts_as_expression(SPAN, registered, js.ty_unknown(), js),
            self.compile_type(ty),
            js,
        )
    }

    /// `closure`, made a function pointer at `span` in code of no type parameters, as the
    /// module's constant, registered under its place's key the first time.
    pub(crate) fn hoisted_pointer(
        &self,
        closure: JsExpression<'a>,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let key = place_key(span);
        let known = self
            .hoisted_pointers
            .borrow()
            .iter()
            .find(|(hoisted, _)| *hoisted == key)
            .map(|(_, name)| name.clone());
        if let Some(name) = known {
            return self.js.ident(&name);
        }
        // Module-level, named by the place, as no name of the program's can be.
        let name = format!("pointed${}_{}", span.krate.0, span.index);
        // Typed, as what makes the value is typed by where it is used.
        let declared = self.compile_type(ty);
        let mut registrations = self.object_registrations.borrow_mut();
        registrations.push(self.js.let_decl(&name, Some(declared), Some(closure), true));
        registrations.push(self.js.expr_stmt(self.js.call(
            self.island_member(IslandMember::RegisterValue),
            [self.js.string(&key), self.js.ident(&name)],
        )));
        self.hoisted_pointers.borrow_mut().push((key, name.clone()));
        self.js.ident(&name)
    }

    /// Whether a function value made at `span` is one value wherever it is evaluated: made in
    /// code of no type parameters, or naming none of the generic code's it is made in.
    pub(crate) fn makes_one_value(&self, span: SpanId) -> bool {
        self.krate.plain_values.contains(&span)
            || self
                .item
                .get()
                .is_some_and(|item| plain_function(self.index, item))
    }

    /// The function value `make` makes at `span`, which is the module's constant where it is one
    /// value, registered under the place's key: the same function wherever it is evaluated, which
    /// a worker's message can name.
    pub(crate) fn hoisted_value(
        &self,
        span: SpanId,
        ty: &Type,
        make: impl FnOnce() -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        if !self.makes_one_value(span) {
            return match self.value_instances_here() {
                Some(values) => self.instance_value(values, span, ty, make),
                None => make(),
            };
        }
        let mut made = None;
        let statements = self.collect(|| made = Some(make()));
        let Some(made) = made else {
            return self.js.undefined();
        };
        let value = if statements.is_empty() {
            made
        } else {
            let mut body = statements;
            body.push(self.js.ret(Some(made)));
            self.js
                .call(self.js.arrow(Vec::new(), None, body), Vec::new())
        };
        self.hoisted_pointer(value, ty, span)
    }

    /// The registration of each payload of an `io::Error` the crate's island may give back as its
    /// value whose type the module declares: the island's codec of its value, which may hold
    /// what stays in the island, and what makes its error vtable; the island gives one as a
    /// value only where the program has registered. A message copies one as any object, where
    /// one can. The crate's modules that call the island import this one
    /// (`paths::payload_modules`).
    pub(crate) fn payload_registrations(&self) {
        for payload in &self.krate.island_payloads {
            let declared = self
                .krate
                .symbols
                .get(payload.symbol)
                .is_some_and(|symbol| symbol.module == self.module.id);
            if !declared {
                continue;
            }
            let source = Type::Adt(payload.symbol, Tys::new(Vec::new()), Box::default());
            let Some(proof) = payload
                .boxed
                .nested
                .iter()
                .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Error))
            else {
                self.error(
                    payload.span,
                    "rydshift: the payload of an `io::Error` without its `Error` proof",
                );
                continue;
            };
            let copy = payload.boxed.object_copy.as_deref();
            let made = MadeObject {
                trait_id: TraitId::Std(StdTrait::Error),
                proof,
                layout: payload.boxed.layouts,
                owned: Some(&source),
                copy,
                lent: None,
            };
            let key = copy.map(|copy| self.object_copy_key(&made, copy, payload.span));
            self.payload_registration(&made, &source, payload, key.as_deref());
        }
    }

    /// The registration of how the island writes `payload`, of `source`, an object of which
    /// `made` makes: its vtable carries `key` where a message copies one.
    fn payload_registration(
        &self,
        made: &MadeObject<'_>,
        source: &Type,
        payload: &IslandPayload,
        key: Option<&str>,
    ) {
        let mut vtable: Option<JsExpression<'a>> = None;
        let mut statements = self.collect(|| {
            vtable = self.object_vtable(made.trait_id, made.proof, made.owned, key, payload.span);
        });
        let Some(vtable) = vtable else {
            return;
        };
        statements.push(self.js.ret(Some(vtable)));
        let layout = self
            .site_layouts(made.layout, payload.span)
            .into_iter()
            .next()
            .unwrap_or_else(|| self.js.undefined());
        let registration = self.js.expr_stmt(self.js.call(
            self.island_member(IslandMember::RegisterPayload),
            [
                self.js.string(&payload.identity.to_string()),
                self.wire(source, payload.span),
                self.js.arrow(Vec::new(), None, statements),
                layout,
            ],
        ));
        self.object_registrations.borrow_mut().push(registration);
    }

    /// The key `made`, an object made at `span`, is copied by, registered the first time.
    pub(super) fn object_copy_key(
        &self,
        made: &MadeObject<'_>,
        copy: &ObjectCopy,
        span: SpanId,
    ) -> String {
        let key = place_key(span);
        if self.registered_objects.borrow().contains(&key) {
            return key;
        }
        self.registered_objects.borrow_mut().push(key.clone());
        let mut vtable: Option<JsExpression<'a>> = None;
        let mut statements = self.collect(|| {
            vtable = self.object_vtable(made.trait_id, made.proof, made.owned, Some(&key), span);
        });
        let Some(vtable) = vtable else {
            return key;
        };
        statements.push(self.js.ret(Some(vtable)));
        let layout = self
            .site_layouts(made.layout, span)
            .into_iter()
            .next()
            .unwrap_or_else(|| self.js.undefined());
        let wire = self.message_wire(&made.proof.trait_ref.self_ty, &copy.proofs, span);
        let registration = self.js.expr_stmt(self.js.call(
            self.island_member(IslandMember::RegisterObject),
            [
                self.js.string(&key),
                wire,
                self.js.arrow(Vec::new(), None, statements),
                layout,
            ],
        ));
        self.object_registrations.borrow_mut().push(registration);
        key
    }
}
