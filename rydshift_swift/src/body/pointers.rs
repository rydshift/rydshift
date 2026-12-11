//! Raw pointers, each what a `&mut` of its pointee is or `nil`: made of references, read through,
//! and the standard library's functions on them, through the runtime's `RawPointers`. Only a
//! pointer to an object of the runtime's, or to a value an island keeps, has an address.

use rydshift_ir::coercion::{NullCheck, NullMade, Replaced};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::Lowering;
use super::operators::infix;
use super::references::without_copy;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Expression as SwiftExpression, Generic, Literal, Requirement, Statement,
};
use crate::types::{Addressing, mutable_reference_is_object};

pub(crate) const VALUE_ADDRESS: &str = "rydshift: this reads the address a raw pointer holds, and what it points at is a value Swift holds by value, which has no address";
const REPLACED: &str = "rydshift: a raw pointer to an object in a place this function gives a new value whole while the pointer may live, which Swift holds as the object the pointer was made of";

/// `RawPointers.<name>`.
fn raw(name: &str) -> SwiftExpression {
    Runtime::RawPointers.value().member(name)
}

/// What a raw pointer of `ty` points at.
fn pointee_of(ty: Option<&Type>) -> Option<&Type> {
    match ty {
        Some(Type::RawPointer { pointee, .. }) => Some(pointee),
        _ => None,
    }
}

impl SwiftCodegen<'_> {
    /// How a pointer to `pointee` has an address; refused at `span` where it has none.
    pub(crate) fn addressed(&self, pointee: &Type, span: SpanId) -> Option<Addressing> {
        let addressing = self.pointer_addressing(pointee);
        match addressing {
            None => self.error(span, VALUE_ADDRESS),
            Some(Addressing::Valued | Addressing::Dynamic) => {
                self.context.addresses.borrow_mut().read(pointee);
            }
            Some(Addressing::Erased | Addressing::Object | Addressing::Kept) => {}
        }
        addressing
    }

    /// `<kind of pointers to pointee>.<name>`.
    fn kind_member(&self, pointee: &Type, name: &str, span: SpanId) -> Option<SwiftExpression> {
        Some(SwiftExpression::TypeName(self.pointer_kind(pointee, Some(span))?).member(name))
    }

    /// The address of `value`, a pointer to `pointee`, as a `usize`; refused at `span` where
    /// Swift holds what it points at by value.
    pub(crate) fn pointer_address(
        &self,
        value: SwiftExpression,
        pointee: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        self.addressed(pointee, span)?;
        Some(
            self.kind_member(pointee, "address", span)?
                .call(vec![value]),
        )
    }

    /// Whether the pointers `left` and `right` to `pointee` are the same: the same object, or the
    /// same address and metadata.
    fn pointers_same(
        &self,
        (left, right): (SwiftExpression, SwiftExpression),
        pointee: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        Some(match self.addressed(pointee, span)? {
            Addressing::Object => infix("===", left, right),
            Addressing::Erased | Addressing::Kept | Addressing::Valued | Addressing::Dynamic => {
                self.kind_member(pointee, "same", span)?
                    .call(vec![left, right])
            }
        })
    }

    /// `value`, a pointer of type `from`, cast `as to`: another pointer, or its address.
    pub(crate) fn pointer_cast(
        &self,
        value: SwiftExpression,
        (from, to): (&Type, &Type),
        scope: (&[Generic], &[Requirement]),
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(source) = pointee_of(Some(from)) else {
            self.error(span, "rydshift: a pointer cast of no pointer");
            return None;
        };
        let target = match to {
            Type::RawPointer { pointee, .. } => pointee.as_ref(),
            Type::Int(_) => {
                let address = self.pointer_address(value, source, span)?;
                return self.cast_value(address, &Type::Int(IntType::Usize), to, scope, span);
            }
            _ => {
                self.error(
                    span,
                    "rydshift: a raw pointer cast as no pointer or integer",
                );
                return None;
            }
        };
        match (source, target) {
            _ if source == target => Some(value),
            (Type::TraitObject(source), Type::TraitObject(target))
                if source.trait_id == target.trait_id =>
            {
                Some(value)
            }
            // Erased to `*const ()`, a pointer keeps the object it points at, or what it is
            // beside its address.
            (_, Type::Unit) => {
                self.addressed(source, span)?;
                Some(self.kind_member(source, "erased", span)?.call(vec![value]))
            }
            (Type::Unit, _) => match self.pointer_addressing(target) {
                Some(
                    Addressing::Object
                    | Addressing::Kept
                    | Addressing::Valued
                    | Addressing::Dynamic,
                ) => Some(
                    self.kind_member(target, "unerased", span)?
                        .call(vec![value]),
                ),
                Some(Addressing::Erased) | None => {
                    let held = self.pointer_target(&Ty::new(target.clone()), Some(span))?;
                    Some(self.kind_member(source, "unerased", span)?.call_with(vec![
                        Argument::unlabelled(value),
                        Argument {
                            label: Some("as".to_owned()),
                            value: SwiftExpression::Metatype(held),
                        },
                    ]))
                }
            },
            _ => {
                self.error(
                    span,
                    "rydshift: a cast between raw pointers to different types was not classified as reaching memory; this is a bug in rydshift",
                );
                None
            }
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The pointer `operand`, a reference, is made, without where its place lies: the reference
    /// where a `&mut` or an object is written as it is, and of a shared one to a value Swift holds
    /// by value, the `MutRef` of the place it borrows, which reads what is written there later.
    pub(crate) fn unplaced_pointer(
        &mut self,
        operand: &'ir Expression,
        replaced: Replaced,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Reference { mutable, pointee } = &operand.ty else {
            self.module
                .error(span, "rydshift: a raw pointer made of no reference");
            return None;
        };
        let object = mutable_reference_is_object(pointee);
        match replaced {
            Replaced::Kept => {}
            Replaced::Itself | Replaced::Holder if !object => {}
            Replaced::Itself | Replaced::Holder => {
                self.module.error(span, REPLACED);
                return None;
            }
        }
        if *mutable || object {
            return self.value(operand, out);
        }
        // A shared slice is a view no write reaches.
        if let Type::Slice(_) = pointee.as_ref() {
            let shared = self.value(operand, out)?;
            return Some(
                Runtime::MutSlice
                    .value()
                    .call_labelled("slice", raw("fixed").call(vec![shared])),
            );
        }
        if let ExpressionKind::Borrow {
            mutable: false,
            place,
        } = &operand.kind
            && self.place_written(place)
        {
            return self.mutable_borrow(place, span, out);
        }
        let value = self.value(operand, out)?;
        Some(raw("fixed").call(vec![value]))
    }

    /// Whether Swift holds `place` where a write reaches it: in a variable, or behind a `&mut`.
    fn place_written(&self, place: &Expression) -> bool {
        match &without_copy(place).kind {
            ExpressionKind::Local(local) => self.variable(*local),
            ExpressionKind::TupleField { base, .. }
            | ExpressionKind::Field { base, .. }
            | ExpressionKind::Index { base, .. } => self.place_written(base),
            ExpressionKind::Deref(inner) => {
                matches!(inner.ty, Type::Reference { mutable: true, .. })
            }
            _ => false,
        }
    }

    /// The reference of type `ty` the pointer `operand` is read as, checked for null as `check`
    /// says Rust's checks of undefined behavior do.
    pub(crate) fn pointer_reference(
        &mut self,
        operand: &'ir Expression,
        check: Option<&NullCheck>,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(pointee) = pointee_of(Some(&operand.ty)) else {
            self.module
                .error(span, "rydshift: a reference made of no raw pointer");
            return None;
        };
        let pointer = self.value(operand, out)?;
        let location = match check {
            Some(check) => Some(self.caller_location(check.location, span)?),
            None => None,
        };
        let object = mutable_reference_is_object(pointee);
        let checked = match (check.map(|check| &check.made), location) {
            (Some(NullMade::Reference), Some(location)) => {
                raw("referenced").call_with(vec![Argument::unlabelled(pointer), at(location)])
            }
            (Some(NullMade::Place), Some(location)) => {
                raw("dereferenced").call_with(vec![Argument::unlabelled(pointer), at(location)])
            }
            (Some(NullMade::SizedPlace(site)), Some(location)) => {
                let kind = self.module.handed_layout_kind(*site, span)?;
                raw("dereferenced").call_with(vec![
                    Argument::unlabelled(pointer),
                    Argument {
                        label: Some("layout".to_owned()),
                        value: SwiftExpression::TypeName(kind).member("rust"),
                    },
                    at(location),
                ])
            }
            // A pointer erased to `*const ()` reads the unit wherever it points.
            _ if matches!(pointee, Type::Unit) => {
                out.push(Statement::Assign {
                    target: SwiftExpression::name("_"),
                    value: pointer,
                });
                SwiftExpression::Tuple(Vec::new())
            }
            _ if object || matches!(pointee, Type::Slice(_) | Type::Str) => {
                SwiftExpression::Forced(Box::new(pointer))
            }
            _ => raw("place").call(vec![pointer]),
        };
        if matches!(pointee, Type::Unit) {
            if !matches!(checked, SwiftExpression::Tuple(_)) {
                out.push(Statement::Assign {
                    target: SwiftExpression::name("_"),
                    value: checked,
                });
            }
            return Some(match ty {
                Type::Reference { mutable: true, .. } => raw("unit").call(Vec::new()),
                _ => SwiftExpression::Tuple(Vec::new()),
            });
        }
        Some(match ty {
            Type::Reference { mutable: false, .. } if object => checked,
            Type::Reference { mutable: false, .. } if matches!(pointee, Type::Slice(_)) => {
                checked.member("shared")
            }
            Type::Reference { mutable: false, .. } => checked.member("value"),
            _ => checked,
        })
    }

    /// A standard function on raw pointers, `function`, of `arguments`, whose call is of `ty`.
    pub(crate) fn pointer_call(
        &mut self,
        function: MemFunction,
        arguments: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let first = pointee_of(arguments.first().map(|argument| &argument.ty));
        let second = pointee_of(arguments.get(1).map(|argument| &argument.ty));
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let mut next = |what: &str| {
            let value = values.next();
            if value.is_none() {
                self.module
                    .error(span, format!("rydshift: {what} without its pointer"));
            }
            value
        };
        match function {
            MemFunction::PointerNull => Some(SwiftExpression::Typed {
                literal: Literal::Nil,
                ty: self.ty(ty, span)?,
            }),
            MemFunction::PointerIsNull => Some(SwiftExpression::Binary {
                operator: "==",
                lhs: Box::new(next("`is_null`")?),
                rhs: Box::new(SwiftExpression::Literal(Literal::Nil)),
            }),
            MemFunction::PointerAsRef => {
                let pointer = next("`as_ref`")?;
                let pointee = first?;
                let shared = matches!(
                    ty,
                    Type::Std(StdType::Option, held)
                        if matches!(held.first(), Some(Type::Reference { mutable: false, .. }))
                );
                if !shared
                    || (mutable_reference_is_object(pointee) && !matches!(pointee, Type::Unit))
                {
                    return Some(pointer);
                }
                Some(raw("asRef").call(vec![pointer]))
            }
            MemFunction::PointerCast => {
                let pointer = next("a pointer cast")?;
                let from = arguments.first().map(|argument| &argument.ty)?;
                self.module
                    .pointer_cast(pointer, (from, ty), self.cast_scope(), span)
            }
            MemFunction::PointerAddress => {
                let pointer = next("`addr`")?;
                let address = self.module.pointer_address(pointer, first?, span)?;
                self.module.cast_value(
                    address,
                    &Type::Int(IntType::Usize),
                    ty,
                    self.cast_scope(),
                    span,
                )
            }
            MemFunction::PointerEq => {
                let (left, right) = (next("`ptr::eq`")?, next("`ptr::eq`")?);
                self.module.pointers_same((left, right), first?, span)
            }
            MemFunction::PointerAddressEq => {
                let (left, right) = (next("`ptr::addr_eq`")?, next("`ptr::addr_eq`")?);
                let left = self.module.pointer_address(left, first?, span)?;
                let right = self.module.pointer_address(right, second?, span)?;
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(left),
                    rhs: Box::new(right),
                })
            }
            MemFunction::CounterIntoRaw => {
                let counter = next("`into_raw`")?;
                let pointee = pointee_of(Some(ty))?;
                if mutable_reference_is_object(pointee) {
                    return Some(counter.member("value"));
                }
                // The value an `Rc` holds is shared, which no write reaches, and lies in the
                // counter's allocation.
                let held = self.fresh("counter");
                out.push(Statement::Let {
                    name: held.clone(),
                    ty: None,
                    value: Some(counter),
                });
                let lying = Runtime::PlaceAddress
                    .value()
                    .call(vec![SwiftExpression::name(&held)]);
                Some(raw("fixed").call_with(vec![
                    Argument::unlabelled(SwiftExpression::name(&held).member("value")),
                    Argument {
                        label: Some("at".to_owned()),
                        value: lying,
                    },
                ]))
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
            | MemFunction::Discriminant
            | MemFunction::FunctionAddressEq => {
                self.module
                    .error(span, "rydshift: this is not an operation on a raw pointer");
                None
            }
        }
    }

    /// `lhs op rhs` of two raw pointers to `pointee`, which Rust compares by their addresses.
    pub(crate) fn pointer_comparison(
        &mut self,
        op: BinaryOp,
        (lhs, rhs): (&'ir Expression, &'ir Expression),
        pointee: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.module.addressed(pointee, span)?;
        let mut values = self.operands([lhs, rhs].into_iter(), out)?.into_iter();
        let (Some(left), Some(right)) = (values.next(), values.next()) else {
            self.module
                .error(span, "rydshift: an operator with other than two operands");
            return None;
        };
        let key = self.module.kind_member(pointee, "key", span)?;
        let keyed = |value| key.clone().call(vec![value]);
        let (operator, left, right) = match op {
            BinaryOp::Eq => return self.module.pointers_same((left, right), pointee, span),
            BinaryOp::Ne => {
                let same = self.module.pointers_same((left, right), pointee, span)?;
                return Some(SwiftExpression::Prefix {
                    operator: "!",
                    operand: Box::new(same),
                });
            }
            BinaryOp::Lt => ("<", keyed(left), keyed(right)),
            BinaryOp::Le => ("<=", keyed(left), keyed(right)),
            BinaryOp::Gt => (">", keyed(left), keyed(right)),
            BinaryOp::Ge => (">=", keyed(left), keyed(right)),
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr => {
                self.module.error(
                    span,
                    "rydshift: rustc type-checked an arithmetic operator on raw pointers",
                );
                return None;
            }
        };
        Some(infix(operator, left, right))
    }

    /// The generics and requirements of the function a cast is in.
    pub(crate) fn cast_scope(&self) -> (&[Generic], &[Requirement]) {
        match &self.machine_scope {
            Some(scope) => (scope.generics.as_slice(), scope.requirements.as_slice()),
            None => (&[][..], &[][..]),
        }
    }
}

/// The `at:` argument of a location.
fn at(location: SwiftExpression) -> Argument {
    Argument {
        label: Some("at".to_owned()),
        value: location,
    }
}
