//! Shared references to values TypeScript holds by value, where the crate reads the addresses of
//! pointers to them (`rydshift_ir::places::Addressed`). Such a reference is the `Ref` of the place
//! it was made of, with that place's address, wherever its type is written, as a `&mut` of a value
//! held by value is; where it is read as a value, its `Ref` is read.
//!
//! Code that holds it as the value, a trait's method or generic code, takes and gives the value,
//! and a reference made of no place the back end names, such as a pattern's `ref` binding, is a
//! `Ref` of no address. Each local that may hold one is followed to where its place is read or it
//! is handed on, and a pointer made there is refused as one made of an unnamed place is. What the
//! standard library's getters give lies where the driver lays out their elements.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::CallItem;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::item::{Code, Function, Item};
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::{LocalId, SpanId, SymbolId};
use rydshift_ir::types::Type;

mod bounded;
pub(crate) mod boxes;
pub(crate) mod called;
mod followed;
pub(crate) mod given;
pub(crate) mod signatures;

use called::Handed;
use signatures::Slot;

use super::super::TsCodegen;
use super::super::body::Dest;
use super::super::runtime::RuntimeValue;
use super::super::runtime::javascript::ReferenceField;
use super::access::without_copy;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// Whether a shared reference to `pointee` keeps the place it was made of. Text keeps where
    /// its first byte lies (`str/placed.ts`).
    pub(crate) fn addressed_pointee(&self, pointee: &Type) -> bool {
        !matches!(pointee, Type::Slice(_) | Type::TraitObject(_))
            && self.addressed.own().holds(pointee)
            && self.held_by_value(pointee)
    }

    /// Whether a mutable reference to `pointee`, the `Ref` made for the borrow, keeps where the
    /// place it was made of lies: where TypeScript holds `pointee` by value and the crate reads
    /// the address of a pointer to one.
    pub(crate) fn addressed_mutable_pointee(&self, pointee: &Type) -> bool {
        self.addressed_pointee(pointee)
    }

    /// The `Ref` of the mutable borrow `borrow` of `place`, placed where that place lies where the
    /// reference keeps it, and refused where the place cannot be named.
    pub(crate) fn placed_mutable_borrow(
        &self,
        borrow: &Expression,
        place: &Expression,
    ) -> JsExpression<'a> {
        let addressed = self.addressed_mutable_pointee(&place.ty);
        if addressed && let Some(placed) = self.placed_guarded_part(borrow, place) {
            return placed;
        }
        if addressed && let Some(placed) = self.placed_slice_element(place) {
            return placed;
        }
        if addressed
            && let ExpressionKind::Deref(element) = &without_copy(place).kind
            && let Some(placed) = self.placed_index(without_copy(element))
        {
            return placed;
        }
        let made = self.mutable_borrow(place, borrow.span);
        if !addressed {
            return made;
        }
        // A reborrow `&mut *reference` is the `Ref` it borrows again, placed where that was.
        if let ExpressionKind::Deref(inner) = &without_copy(place).kind
            && matches!(inner.ty, Type::Reference { mutable: true, .. })
        {
            return made;
        }
        match self.borrowed_address(borrow, place, self.place_within(borrow.span)) {
            Some(lying) => self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "placed"),
                [made, lying],
            ),
            None => {
                self.reached_through(place, &place.ty);
                self.unplaced(&place.ty, borrow.span);
                made
            }
        }
    }

    /// Whether what `item` gives is made by borrows of this generation of the crate, which places
    /// them: a function generated with the crate's code, with no parameter its result is generic over, and a
    /// raw pointer's `as_ref`.
    pub(crate) fn places_its_borrows(&self, item: &CallItem) -> bool {
        match item {
            CallItem::Function(symbol) => {
                self.addressed.alike(symbol.krate)
                    && self
                        .index
                        .function(*symbol)
                        .is_some_and(|callee| !callee.function.output.mentions_parameters())
            }
            // A raw pointer's `as_ref` gives the `Ref` the pointer is, placed where it was made.
            CallItem::Std(StdItem::Mem(MemFunction::PointerAsRef)) => true,
            CallItem::TraitMethod { .. } | CallItem::Std(_) | CallItem::Host(_) => false,
        }
    }

    /// Whether `ty` is an addressed reference.
    pub(crate) fn addressed_reference(&self, ty: &Type) -> bool {
        matches!(ty, Type::Reference { mutable: false, pointee } if self.addressed_pointee(pointee))
    }

    /// Whether `function`, called directly, is handed and gives addressed references as `Ref`s:
    /// a function of a module or of a type's own impl, which no trait's method stands for that
    /// code holding the trait's parameters calls.
    pub(crate) fn addresses_signature(&self, function: &Function) -> bool {
        let own = match self.index.item_of(function.symbol) {
            Some(Item::Function(_)) => true,
            Some(Item::Impl(implementation)) => implementation.trait_ref.is_none(),
            Some(Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) | Item::Trait(_)) | None => {
                false
            }
        };
        own && matches!(
            function.code,
            Code::Body { .. } | Code::Declared { .. } | Code::Island(_)
        )
    }

    /// Whether the parameter of `function` of type `ty` is an addressed reference it is handed.
    pub(crate) fn addressed_parameter(&self, function: &Function, ty: &Type) -> bool {
        if let Type::Reference {
            mutable: false,
            pointee,
        } = ty
        {
            self.addresses_signature(function)
                && self.addressed_reference(ty)
                && self.addressed.signature_holds(function, pointee)
        } else {
            false
        }
    }

    /// Whether `expression`, an addressed reference, is compiled as its `Ref`: everything of its
    /// type is, but a borrow, which `compile_addressed` places, what code that holds it as the
    /// value gives (`given.rs`), and a value a block or a branch delivers.
    pub(crate) fn holds_addressed(&self, expression: &Expression) -> bool {
        if !self.addressed_reference(&expression.ty) {
            return false;
        }
        let inner = without_copy(expression);
        if let ExpressionKind::Local(local) = &inner.kind {
            return !self.valued_locals.borrow().contains(local);
        }
        if let ExpressionKind::Scope { value, .. } | ExpressionKind::Temporary { value, .. } =
            &inner.kind
        {
            return self.holds_addressed(value);
        }
        if let ExpressionKind::Call { call, arguments } = &inner.kind {
            return self.gives_ref(call, arguments, &inner.ty, inner.span);
        }
        // The crate's constant gives the `Ref` its value is made as.
        if let ExpressionKind::Constant { symbol, .. } = &inner.kind {
            return matches!(self.index.item_of(*symbol), Some(Item::Constant(_)));
        }
        // A place is held where it lies, and what a callable gives is as its signature holds it.
        matches!(
            inner.kind,
            ExpressionKind::Index { .. }
                | ExpressionKind::Field { .. }
                | ExpressionKind::TupleField { .. }
                | ExpressionKind::StdField { .. }
                | ExpressionKind::Deref(_)
                | ExpressionKind::Try { .. }
                | ExpressionKind::CallValue { .. }
        )
    }

    /// `value`, `expression` compiled as it is stored, read as the value it refers to where it is
    /// an addressed reference's `Ref`.
    pub(crate) fn read_addressed(
        &self,
        expression: &Expression,
        value: JsExpression<'a>,
    ) -> JsExpression<'a> {
        if !self.holds_addressed(expression) {
            return value;
        }
        // Generic code is handed the object itself where what it is instantiated at is one.
        match &expression.ty {
            Type::Reference { pointee, .. } if generic_pointee(pointee) => {
                self.js.call(self.runtime(RuntimeValue::Deref), [value])
            }
            _ => self.js.member(value, ReferenceField::Value.as_str()),
        }
    }

    /// `expression`, an addressed reference, as the `Ref` kept where `keeping` says.
    pub(crate) fn compile_addressed(
        &self,
        expression: &Expression,
        keeping: Keeping,
    ) -> JsExpression<'a> {
        let Type::Reference { pointee, .. } = &expression.ty else {
            return self.compile_expr(expression);
        };
        // An object, and the array a slice is, lies in itself wherever it is handed.
        if matches!(**pointee, Type::Slice(_)) || !self.held_by_value(pointee) {
            return self.compile_expr(expression);
        }
        let pointee = pointee.as_ref().clone();
        let inner = without_copy(expression);
        if self.holds_addressed(inner) {
            let raw = self.expression(inner);
            if let ExpressionKind::TupleField { base, .. } = &inner.kind
                && let ExpressionKind::Local(tuple) = &without_copy(base).kind
                && self.called_with.get() == Some(*tuple)
            {
                return self.unplaced_addressed(raw, &pointee, keeping, inner.span);
            }
            if let ExpressionKind::Local(local) = &inner.kind {
                match keeping {
                    Keeping::Local(to) => self.copy_addressed(*local, to),
                    Keeping::Elsewhere => match self.handed_on(inner.span) {
                        Some(Handed::Unread) => {}
                        Some(Handed::To(parameter)) => {
                            self.hand_addressed(*local, &pointee, expression.span, Some(parameter))
                        }
                        None => self.use_addressed(*local, &pointee, expression.span),
                    },
                }
            }
            return raw;
        }
        if let ExpressionKind::Borrow {
            mutable: false,
            place,
        } = &inner.kind
        {
            // `&*r` of a reference `r` that keeps its place is `r`.
            if let ExpressionKind::Deref(referent) = &without_copy(place).kind {
                if self.addressed_reference(&referent.ty) {
                    return self.compile_addressed(referent, keeping);
                }
                // So is one of a `&mut` of a type parameter, which is an object or its place's `Ref`.
                if generic_pointee(&pointee)
                    && matches!(referent.ty, Type::Reference { mutable: true, .. })
                    && matches!(without_copy(referent).kind, ExpressionKind::Local(_))
                {
                    return self.compile_expr(referent);
                }
                // Boxed text lies in its cell, wherever the box is held, and so does any other value
                // a cell holds.
                if self.boxed_text_cell(&referent.ty)
                    || self.celled_box_type(&referent.ty)
                        && !self.addressed.may_be_unsized(&pointee)
                {
                    return self.box_lent(self.compile_expr(referent), &referent.ty);
                }
            }
            let lying = self.borrowed_address(inner, place, self.place_within(inner.span));
            if lying.is_none()
                && let Some(placed) = self.placed_slice_element(place)
            {
                return self.generic_part(placed, &pointee);
            }
            if lying.is_none() {
                if let Some(placed) = self.placed_guarded_part(inner, place) {
                    return placed;
                }
                // `&*r` of what only a call gives as a `&mut` is that `Ref`, which keeps its place.
                if let ExpressionKind::Deref(referent) = &without_copy(place).kind
                    && matches!(referent.ty, Type::Reference { mutable: true, .. })
                    && self.addressed_mutable_pointee(&pointee)
                {
                    return self.compile_expr(referent);
                }
                self.reached_through(place, &pointee);
            }
            // A reference to a reference that keeps its place refers to that one's `Ref`.
            let value = self.compile_held(place);
            let fixed = self
                .js
                .call(self.runtime_member(RuntimeValue::Ptr, "fixed"), [value]);
            return match lying {
                Some(lying) => self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "placed"),
                    [fixed, lying],
                ),
                None => self.unplaced_addressed(fixed, &pointee, keeping, inner.span),
            };
        }
        // What a block-like expression gives is delivered to a `Ref` local in each of its arms.
        if matches!(
            inner.kind,
            ExpressionKind::Block(_)
                | ExpressionKind::Scope { .. }
                | ExpressionKind::If { .. }
                | ExpressionKind::Match { .. }
                | ExpressionKind::Labelled { .. }
                | ExpressionKind::Loop { .. }
        ) {
            let name = self.temp("addressed");
            self.push(
                self.js
                    .let_decl(&name, Some(self.addressed_type(&pointee)), None, false),
            );
            self.expression_into(expression, &Dest::Addressed(name.clone(), keeping));
            return self.js.ident(&name);
        }
        // A literal lies in storage of its own, reserved once wherever it is written, and the
        // text of a constant that is one where that literal does, whichever use reads it.
        if let ExpressionKind::Literal(Literal::Str(text)) = &inner.kind {
            return self.literal_text(text, inner.span);
        }
        if let ExpressionKind::Constant { symbol, .. } = &inner.kind
            && let Some(Item::Constant(constant)) = self.index.item_of(*symbol)
            && let ExpressionKind::Literal(Literal::Str(text)) = &constant.body.value.kind
        {
            return self.literal_text(text, constant.body.value.span);
        }
        // A reference made of a raw pointer is the `Ref` the pointer is, which keeps its place.
        if let ExpressionKind::Coerce {
            kind: CoercionKind::PointerReference { check },
            operand,
        } = &inner.kind
        {
            let pointer = self.compile_expr(operand);
            return self.pointer_checked(pointer, check.as_ref(), &operand.ty, inner.span);
        }
        if let Some(placed) = self
            .placed_lent(inner)
            .or_else(|| self.placed_by_bound(inner, &pointee))
            .or_else(|| self.placed_index(inner))
        {
            return self.generic_part(placed, &pointee);
        }
        self.given_through(inner, &pointee);
        let value = self.compile_expr(expression);
        let fixed = self
            .js
            .call(self.runtime_member(RuntimeValue::Ptr, "fixed"), [value]);
        // What a pattern bound lies where the driver measured it, where that is named.
        if let ExpressionKind::Local(local) = &inner.kind
            && let Some(lying) = self.known_place(*local)
        {
            return self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "placed"),
                [fixed, lying],
            );
        }
        self.unplaced_addressed(fixed, &pointee, keeping, inner.span)
    }

    /// The type of an addressed reference to `pointee`: the `Ref` of its place, or, of a type
    /// parameter, the object itself where what it is instantiated at is one.
    pub(crate) fn addressed_type(&self, pointee: &Type) -> oxc_ast::ast::TSType<'a> {
        let placed = self.runtime_type_with_arguments(
            super::super::runtime::types::RuntimeType::Ref,
            vec![self.compile_type(pointee)],
        );
        if generic_pointee(pointee) {
            return self.js.ty_union(vec![self.compile_type(pointee), placed]);
        }
        placed
    }

    /// Where the place the addressed reference local `local` refers to lies, read at `span`.
    pub(crate) fn addressed_place(
        &self,
        local: LocalId,
        pointee: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let name = self.local_name(local)?;
        self.use_addressed(local, pointee, span);
        // An object generic code is handed lies in itself, and has no place of its own.
        let place = if generic_pointee(pointee) {
            "genericPlace"
        } else {
            "placeOf"
        };
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, place),
            [self.js.ident(&name)],
        ))
    }

    /// What the parameter of type `ty`, a reference to `pointee`, is handed no place of where the
    /// call its function is handed to feeds it `fed`. `None` where it is handed the `Ref` of a
    /// value held by value or, as a reference to a type parameter, an object.
    fn unfed<'ty>(
        &self,
        fed: Option<&'ty Type>,
        ty: &Type,
        pointee: &'ty Type,
    ) -> Option<&'ty Type> {
        if fed == Some(ty) {
            return None;
        }
        let Some(Type::Reference { pointee: item, .. }) = fed.filter(|_| generic_pointee(pointee))
        else {
            return Some(pointee);
        };
        let placed = !self.held_by_value(item)
            || matches!(**item, Type::Slice(_))
            || self.addressed_pointee(item);
        (!placed).then_some(item.as_ref())
    }

    /// The function `symbol` as a value, which code calls with addressed references as their
    /// `Ref`s or, as the standard library and generic code do, as their values: one it takes as
    /// the value is read through, and one it takes as its `Ref` is made one, of no address, where
    /// the standard call it is handed to feeds it other than the `Ref`s of what its receiver
    /// yields. One it gives as the value is made a `Ref` of no address.
    pub(crate) fn function_as_value(
        &self,
        value: JsExpression<'a>,
        symbol: SymbolId,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(callee) = self.index.function(symbol) else {
            return value;
        };
        let fed = self.fed_at(span);
        let (mut valued, mut refs, mut copies) = (Vec::new(), Vec::new(), Vec::new());
        for (position, ty) in callee.function.parameter_types().iter().enumerate() {
            let Type::Reference { pointee, .. } = ty.as_ref() else {
                continue;
            };
            if !self.addressed_reference(ty) {
                continue;
            }
            let at = self.js.number(crate::index_number(position));
            if !self.signature_ref(callee.function, Slot::Parameter(position), ty) {
                valued.push(at);
            } else if let Some(copy) = self.lent_value_copy((span, position), pointee, fed.as_ref())
            {
                copies.push(copy);
            } else if let Some(fed) = &fed
                && let Some(refused) = self.unfed(fed.as_ref(), ty, pointee)
            {
                self.unplaced(refused, span);
                refs.push(at);
            }
        }
        let output = &callee.function.output;
        let returns = self.addressed_reference(output)
            && !self.signature_ref(callee.function, Slot::Output, output);
        if let (true, Type::Reference { pointee, .. }) = (returns, output) {
            self.unplaced(pointee, span);
        }
        // A copy the standard library lends it is made a reference to where the copy lies.
        let value = if copies.is_empty() {
            value
        } else {
            self.js.call(
                self.runtime_member(RuntimeValue::Ptr, "lentCopies"),
                [value, self.js.array(copies)],
            )
        };
        if valued.is_empty() && refs.is_empty() && !returns {
            return value;
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Ptr, "adapted"),
            [
                value,
                self.js.array(valued),
                self.js.array(refs),
                self.js.bool(returns),
            ],
        )
    }
}

/// Whether `pointee` is a type parameter or a projection, which generic code is handed an object
/// of where it is instantiated at one, and a `Ref` of its place otherwise.
pub(crate) fn generic_pointee(pointee: &Type) -> bool {
    matches!(pointee, Type::Parameter(_) | Type::Projection { .. })
}
