//! Raw pointers, each the reference it was made of or null: their casts and the standard
//! library's operations on them, through the runtime's `Ptr` (their records are `pointer_records.rs`).

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::coercion::{NullCheck, NullMade, PlaceWithin, Replaced};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;
use super::super::runtime::javascript::ReferenceField;
use super::super::types::is_bigint;
use super::access::without_copy;

/// What a pointer reads an address of: the object it is, or a trait object's data.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Addressed {
    Thin,
    Object,
}

pub(super) const VALUE_ADDRESS: &str = "rydshift: this reads the address a raw pointer holds, and what it points at is a value TypeScript holds by value, which has no address";
const REPLACED: &str = "rydshift: a raw pointer to a place this function gives a new value whole while the pointer may live, which TypeScript holds as the value the pointer was made of";

impl<'a> TsCodegen<'_, 'a> {
    /// Whether TypeScript holds a value of `pointee` by value, with no identity a pointer to it
    /// could keep: a borrow of one is a copy, or a `Ref` made for the borrow.
    pub(super) fn held_by_value(&self, pointee: &Type) -> bool {
        match pointee {
            Type::Unit | Type::TraitObject(_) => false,
            Type::Str | Type::Slice(_) | Type::Parameter(_) | Type::Projection { .. } => true,
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..) => self.reference_is_boxed(pointee),
        }
    }

    /// How a pointer to `pointee` has an address, or `None` once it is refused at `span`. A
    /// `*const ()` is a pointer erased of its type, made only of one to an object.
    pub(crate) fn addressed(&self, pointee: &Type, span: SpanId) -> Option<Addressed> {
        if matches!(pointee, Type::TraitObject(_)) {
            self.address_read(pointee);
            return Some(Addressed::Object);
        }
        // A slice or a string is a view, which no storage of a variable stands for.
        if matches!(pointee, Type::Str | Type::Slice(_)) {
            self.error(span, VALUE_ADDRESS);
            return None;
        }
        // A pointer to a value held by value has the address of where its place lies.
        if self.held_by_value(pointee) {
            self.address_read(pointee);
        }
        Some(Addressed::Thin)
    }

    /// The address of the pointer `value` to `pointee`, as a `usize` is held.
    fn pointer_address(
        &self,
        value: JsExpression<'a>,
        pointee: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let wide = is_bigint(IntType::Usize, self.program.integers);
        let member = match (self.addressed(pointee, span), wide) {
            (None, _) => return self.js.undefined(),
            (Some(Addressed::Thin), true) => "address",
            (Some(Addressed::Thin), false) => "addressNumber",
            (Some(Addressed::Object), true) => "dynAddress",
            (Some(Addressed::Object), false) => "dynAddressNumber",
        };
        self.js
            .call(self.runtime_member(RuntimeValue::Ptr, member), [value])
    }

    /// `value`, a pointer of type `from`, cast as `to`: another pointer, or its address.
    pub(crate) fn pointer_cast(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Type::RawPointer {
            pointee: source, ..
        } = from
        else {
            return self.rejected(span, "rydshift: a pointer cast of no pointer");
        };
        let target = match to {
            Type::RawPointer {
                pointee: target, ..
            } => target,
            Type::Int(_) => {
                let address = self.pointer_address(value, source, span);
                return self.cast(address, &Type::Int(IntType::Usize), to, span);
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => {
                return self.rejected(
                    span,
                    "rydshift: a raw pointer cast as no pointer or integer",
                );
            }
        };
        match (source.as_ref(), target.as_ref()) {
            (Type::TraitObject(_), Type::TraitObject(_)) => value,
            // A pointer to a trait object made thin points at the object's data, which is the
            // object it was made of.
            (Type::TraitObject(_), Type::Unit) => self
                .js
                .call(self.runtime_member(RuntimeValue::Ptr, "dynData"), [value]),
            (Type::TraitObject(_), _) => self.js.as_type(
                self.js
                    .call(self.runtime_member(RuntimeValue::Ptr, "dynData"), [value]),
                self.compile_type(to),
            ),
            _ if source == target => value,
            // Erased to `*const ()`, a pointer keeps the object it is, which only one to an
            // object has to keep.
            (_, Type::Unit) => match self.addressed(source, span) {
                Some(_) => value,
                None => self.js.undefined(),
            },
            (Type::Unit, _) => self.js.as_type(value, self.compile_type(to)),
            _ => self.rejected(
                span,
                "rydshift: a cast between raw pointers to different types was not classified as reaching memory; this is a bug in rydshift",
            ),
        }
    }

    /// A standard function on raw pointers, `function`, of `arguments` written as `values`, whose
    /// call is of type `output`.
    pub(crate) fn pointer_call(
        &self,
        function: MemFunction,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let first = arguments.first().map(|argument| &argument.ty);
        let pointee = |ty: Option<&Type>| match ty {
            Some(Type::RawPointer { pointee, .. }) => Some(pointee.as_ref().clone()),
            _ => None,
        };
        match function {
            MemFunction::PointerNull => js.null(),
            MemFunction::CounterIntoRaw => match values.next() {
                Some(shared) => {
                    let into = match output {
                        Type::RawPointer { pointee, .. }
                            if matches!(pointee.as_ref(), Type::TraitObject(_)) =>
                        {
                            "dynIntoRaw"
                        }
                        Type::RawPointer { pointee, .. }
                            if matches!(
                                pointee.as_ref(),
                                Type::Parameter(_) | Type::Projection { .. }
                            ) =>
                        {
                            "intoRawGeneric"
                        }
                        _ => "intoRaw",
                    };
                    // A value held by value an `Rc` holds no write reaches, which Rust forbids, and
                    // it lies in the counter's allocation.
                    match output {
                        Type::RawPointer { pointee, .. }
                            if self.reference_is_boxed(pointee)
                                && !matches!(
                                    pointee.as_ref(),
                                    Type::Parameter(_) | Type::Projection { .. }
                                ) =>
                        {
                            let counter = self.spill_inferred("counter", shared);
                            let pointer = js.call(
                                self.runtime_member(RuntimeValue::Ptr, into),
                                [js.ident(&counter)],
                            );
                            let fixed =
                                js.call(self.runtime_member(RuntimeValue::Ptr, "fixed"), [pointer]);
                            let lying = js.call(
                                self.runtime_member(RuntimeValue::Ptr, "counted"),
                                [js.ident(&counter)],
                            );
                            js.call(
                                self.runtime_member(RuntimeValue::Ptr, "placed"),
                                [fixed, lying],
                            )
                        }
                        _ => js.call(self.runtime_member(RuntimeValue::Ptr, into), [shared]),
                    }
                }
                None => self.rejected(span, "rydshift: `into_raw` without its pointer"),
            },
            MemFunction::CounterFromRaw => match values.next() {
                Some(pointer) => {
                    let from = match first {
                        Some(Type::RawPointer { pointee, .. })
                            if matches!(pointee.as_ref(), Type::TraitObject(_)) =>
                        {
                            "dynFromRaw"
                        }
                        _ => "fromRaw",
                    };
                    js.call(self.runtime_member(RuntimeValue::Ptr, from), [pointer])
                }
                None => self.rejected(span, "rydshift: `from_raw` without its pointer"),
            },
            MemFunction::PointerAsRef => match (values.next(), output) {
                (Some(pointer), Type::Std(StdType::Option, held)) if held.len() == 1 => {
                    let read = match held.first() {
                        Some(Type::Reference {
                            mutable: false,
                            pointee,
                        }) if self.reference_is_boxed(pointee) => {
                            if matches!(
                                pointee.as_ref(),
                                Type::Parameter(_) | Type::Projection { .. }
                            ) {
                                "asRefDeref"
                            } else {
                                "asRefValue"
                            }
                        }
                        _ => "asRef",
                    };
                    js.call_typed(
                        self.runtime_member(RuntimeValue::Ptr, read),
                        held.iter()
                            .map(|reference| self.compile_type(reference))
                            .collect(),
                        [pointer],
                    )
                }
                _ => self.rejected(span, "rydshift: `as_ref` without its pointer"),
            },
            MemFunction::PointerIsNull => {
                let (Some(pointer), Some(pointee)) = (values.next(), pointee(first)) else {
                    return self.rejected(span, "rydshift: `is_null` without its pointer");
                };
                let data = if matches!(pointee, Type::TraitObject(_)) {
                    js.member(pointer, DynField::Data.as_str())
                } else {
                    pointer
                };
                js.binary(data, BinaryOperator::StrictEquality, js.null())
            }
            MemFunction::PointerCast => match (values.next(), first) {
                (Some(pointer), Some(from)) => self.pointer_cast(pointer, from, output, span),
                _ => self.rejected(span, "rydshift: a pointer cast without its pointer"),
            },
            MemFunction::PointerAddress => match (values.next(), pointee(first)) {
                (Some(pointer), Some(pointee)) => {
                    let address = self.pointer_address(pointer, &pointee, span);
                    self.cast(address, &Type::Int(IntType::Usize), output, span)
                }
                _ => self.rejected(span, "rydshift: `addr` without its pointer"),
            },
            MemFunction::PointerEq => {
                let (Some(left), Some(right), Some(pointee)) =
                    (values.next(), values.next(), pointee(first))
                else {
                    return self.rejected(span, "rydshift: `ptr::eq` without two pointers");
                };
                let member = match self.addressed(&pointee, span) {
                    Some(Addressed::Thin) => "eq",
                    Some(Addressed::Object) => "dynEq",
                    None => return js.undefined(),
                };
                js.call(
                    self.runtime_member(RuntimeValue::Ptr, member),
                    [left, right],
                )
            }
            MemFunction::PointerAddressEq => {
                let second = arguments.get(1).map(|argument| &argument.ty);
                let (Some(left), Some(right), Some(left_pointee), Some(right_pointee)) = (
                    values.next(),
                    values.next(),
                    pointee(first),
                    pointee(second),
                ) else {
                    return self.rejected(span, "rydshift: `ptr::addr_eq` without two pointers");
                };
                let address = |value, pointee: &Type| {
                    let member = match self.addressed(pointee, span)? {
                        Addressed::Thin => "address",
                        Addressed::Object => "dynAddress",
                    };
                    Some(js.call(self.runtime_member(RuntimeValue::Ptr, member), [value]))
                };
                match (address(left, &left_pointee), address(right, &right_pointee)) {
                    (Some(left), Some(right)) => {
                        js.binary(left, BinaryOperator::StrictEquality, right)
                    }
                    _ => js.undefined(),
                }
            }
            MemFunction::Swap
            | MemFunction::Replace
            | MemFunction::Take
            | MemFunction::Drop
            | MemFunction::Forget
            | MemFunction::ManuallyDrop
            | MemFunction::UnsafeCell
            | MemFunction::MaybeUninitNew
            | MemFunction::MaybeUninitUninit
            | MemFunction::MaybeUninitAssume
            | MemFunction::Discriminant
            | MemFunction::FunctionAddressEq => {
                self.rejected(span, "rydshift: this is not an operation on a raw pointer")
            }
        }
    }

    /// The pointer `operand`, a reference, is made: the reference where a `&mut` is written as it
    /// is, and for a value held by value, the place a borrow borrows, which reads what is written
    /// there later. A shared reference that borrows no place here is the value, which a write to
    /// its place would leave the pointer dangling over.
    pub(crate) fn reference_pointer(
        &self,
        operand: &Expression,
        (replaced, within): (Replaced, Option<PlaceWithin>),
        span: SpanId,
    ) -> JsExpression<'a> {
        let made = self.unplaced_pointer(operand, replaced, span);
        self.placed_pointer(made, operand, within, span)
    }

    /// The pointer `operand`, a reference, is made, without where its place lies.
    fn unplaced_pointer(
        &self,
        operand: &Expression,
        replaced: Replaced,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Type::Reference { mutable, pointee } = &operand.ty else {
            return self.rejected(span, "rydshift: a raw pointer made of no reference");
        };
        let held = self.reference_is_boxed(pointee);
        match replaced {
            Replaced::Holder => return self.rejected(span, REPLACED),
            Replaced::Itself if !held => return self.rejected(span, REPLACED),
            Replaced::Itself | Replaced::Kept => {}
        }
        if *mutable || !held || self.generic_reference(&operand.ty) {
            return self.compile_expr(operand);
        }
        let fixed = |value| {
            self.js
                .call(self.runtime_member(RuntimeValue::Ptr, "fixed"), [value])
        };
        match &without_copy(operand).kind {
            ExpressionKind::Borrow { place, .. } => match without_copy(place).kind {
                ExpressionKind::Local(local) if !self.local_written(local) => {
                    fixed(self.compile_expr(place))
                }
                _ => self.mutable_borrow(place, span),
            },
            _ => fixed(self.compile_expr(operand)),
        }
    }

    /// Whether Rust writes the local `local`: it is declared `mut`.
    fn local_written(&self, local: LocalId) -> bool {
        self.body
            .get()
            .and_then(|body| body.local(local))
            .is_some_and(|declared| declared.mutable)
    }

    /// `pointer`, of the raw pointer type `ty`, read as the reference it is: refused null where
    /// `check` says Rust's checks refuse it, and otherwise as it is, which a null pointer only is
    /// where nothing reads it, to a zero-sized value or in a program built without the checks.
    pub(crate) fn pointer_referenced(
        &self,
        pointer: JsExpression<'a>,
        check: Option<&NullCheck>,
        (ty, reference): (&Type, &Type),
        span: SpanId,
    ) -> JsExpression<'a> {
        let checked = self.pointer_checked(pointer, check, ty, span);
        // A `&` of a value held by value is the value the pointer's place holds.
        match reference {
            Type::Reference {
                mutable: false,
                pointee,
            } if self.reference_is_boxed(pointee) && !matches!(pointee.as_ref(), Type::Unit) => {
                if self.generic_reference(&Type::Reference {
                    mutable: true,
                    pointee: pointee.clone(),
                }) {
                    return self.js.call(self.runtime(RuntimeValue::Deref), [checked]);
                }
                self.js.member(checked, ReferenceField::Value.as_str())
            }
            _ => checked,
        }
    }

    /// `pointer`, of the raw pointer type `ty`, not null where `check` refuses it null.
    fn pointer_checked(
        &self,
        pointer: JsExpression<'a>,
        check: Option<&NullCheck>,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // A pointer erased to `*const ()` holds the object it was made of, and reads the unit.
        let unit = matches!(ty, Type::RawPointer { pointee, .. } if matches!(pointee.as_ref(), Type::Unit));
        // TypeScript narrows a local of a null pointer to `null`, so each read names the type.
        let Some(check) = check else {
            return match unit {
                false => js.non_null(js.as_type(pointer, self.compile_type(ty))),
                true if matches!(pointer, JsExpression::Identifier(_)) => js.undefined(),
                true => js.sequence([pointer, js.undefined()]),
            };
        };
        let Some(location) = self.caller_location(check.location, span) else {
            return js.undefined();
        };
        let typed = match ty {
            Type::RawPointer { pointee, .. } if !unit => {
                vec![self.compile_type(&Type::Reference {
                    mutable: true,
                    pointee: pointee.clone(),
                })]
            }
            _ => Vec::new(),
        };
        let ptr = |name: &str| self.runtime_member(RuntimeValue::Ptr, name);
        let checked = match &check.made {
            NullMade::Reference => js.call_typed(ptr("referenced"), typed, [pointer, location]),
            NullMade::Place => js.call_typed(ptr("dereferenced"), typed, [pointer, location]),
            NullMade::SizedPlace(site) => {
                let Some(layout) = self.site_layouts(Some(*site), span).into_iter().next() else {
                    return self.rejected(
                        span,
                        "rydshift: a raw pointer read without the layout of what it points at",
                    );
                };
                js.non_null(js.call_typed(
                    ptr("dereferencedSized"),
                    typed,
                    [pointer, layout, location],
                ))
            }
        };
        if unit {
            return js.sequence([checked, js.undefined()]);
        }
        checked
    }
}
