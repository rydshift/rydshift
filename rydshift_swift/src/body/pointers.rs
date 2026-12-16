//! Raw pointers, each what a `&mut` of its pointee is or `nil`: made of references, read through,
//! and the standard library's functions on them, through the runtime's `RawPointers`. Only a
//! pointer to an object of the runtime's, or to a value an island keeps, has an address.

use rydshift_ir::coercion::{NullCheck, NullMade};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::Lowering;
use super::operators::infix;
use super::references::without_copy;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};
use crate::types::{Addressing, mutable_reference_is_object};

pub(crate) const VALUE_ADDRESS: &str = "rydshift: this reads the address a raw pointer holds, and what it points at is a value Swift holds by value, which has no address";

const OBJECT_ELEMENTS: &str = "rydshift: `as_ptr` of a slice of objects, a pointer to one of which Swift holds as the object, which a slice with no elements has none of";

/// `RawPointers.<name>`.
fn raw(name: &str) -> SwiftExpression {
    Runtime::RawPointers.value().member(name)
}

/// What a raw pointer of `ty` points at.
pub(super) fn pointee_of(ty: Option<&Type>) -> Option<&Type> {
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
    pub(super) fn kind_member(&self, pointee: &Type, name: &str, span: SpanId) -> Option<SwiftExpression> {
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
        scope: CodeScope<'_>,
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
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Reference { mutable, pointee } = &operand.ty else {
            self.module
                .error(span, "rydshift: a raw pointer made of no reference");
            return None;
        };
        let object = mutable_reference_is_object(pointee);
        if *mutable || object {
            return self.value(operand, out);
        }
        // A shared slice is a view no write reaches, which keeps where its elements lie where the
        // crate reads that.
        if self.module.addressed_reference(&operand.ty) && matches!(**pointee, Type::Slice(_)) {
            return self.addressed(operand, Keeping::Elsewhere, out);
        }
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
        (function, layouts): (MemFunction, Option<LayoutSite>),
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
            // The place of a slice's first element, which keeps no address: one the crate reads
            // the address of is refused where it reads it.
            MemFunction::ElementsPointer => {
                let slice = next("`as_ptr`")?;
                let element = pointee_of(Some(ty))?;
                if mutable_reference_is_object(element) {
                    self.module.error(span, OBJECT_ELEMENTS);
                    return None;
                }
                self.module
                    .context
                    .addresses
                    .borrow_mut()
                    .unplaced(element.clone(), span);
                Some(raw("elementsPointer").call(vec![slice]))
            }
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
                    .pointer_cast(pointer, (from, ty), self.code_scope(), span)
            }
            MemFunction::PointerAddress => {
                let pointer = next("`addr`")?;
                let pointee = first?;
                let address = if let Type::Slice(_) = pointee {
                    self.module
                        .elements_address(pointer, pointee, (layouts, 0), span)?
                } else {
                    self.module.pointer_address(pointer, pointee, span)?
                };
                self.module.cast_value(
                    address,
                    &Type::Int(IntType::Usize),
                    ty,
                    self.code_scope(),
                    span,
                )
            }
            MemFunction::PointerEq => {
                let (left, right) = (next("`ptr::eq`")?, next("`ptr::eq`")?);
                let pointee = first?;
                if let Type::Slice(_) = pointee {
                    return self
                        .module
                        .elements_same((left, right), pointee, layouts, span);
                }
                self.module.pointers_same((left, right), pointee, span)
            }
            MemFunction::PointerAddressEq => {
                let (left, right) = (next("`ptr::addr_eq`")?, next("`ptr::addr_eq`")?);
                // The driver hands the layout of each slice's elements, in order.
                let (first, second) = (first?, second?);
                let left = match first {
                    Type::Slice(_) => self.module.elements_address(left, first, (layouts, 0), span)?,
                    _ => self.module.pointer_address(left, first, span)?,
                };
                let position = usize::from(matches!(first, Type::Slice(_)));
                let right = match second {
                    Type::Slice(_) => {
                        self.module
                            .elements_address(right, second, (layouts, position), span)?
                    }
                    _ => self.module.pointer_address(right, second, span)?,
                };
                Some(SwiftExpression::Binary {
                    operator: "==",
                    lhs: Box::new(left),
                    rhs: Box::new(right),
                })
            }
            MemFunction::CounterIntoRaw => {
                let counter = next("`into_raw`")?;
                let pointee = pointee_of(Some(ty))?;
                let into = match pointee {
                    Type::Slice(_) => "intoRawSlice",
                    _ if mutable_reference_is_object(pointee) => "intoRawObject",
                    _ => "intoRaw",
                };
                Some(counter.member(into).call(Vec::new()))
            }
            MemFunction::CounterFromRaw => {
                let pointer = next("`from_raw`")?;
                let from = match first? {
                    Type::Slice(_) => "fromRawSlice",
                    pointee if mutable_reference_is_object(pointee) => "fromRawObject",
                    _ => "fromRaw",
                };
                let counter = self.ty(ty, span)?;
                Some(
                    SwiftExpression::TypeName(counter)
                        .member(from)
                        .call(vec![pointer]),
                )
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
}

/// The `at:` argument of a location.
fn at(location: SwiftExpression) -> Argument {
    Argument {
        label: Some("at".to_owned()),
        value: location,
    }
}
