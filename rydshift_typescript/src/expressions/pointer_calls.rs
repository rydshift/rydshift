//! The standard library's functions on raw pointers, through the runtime's `Ptr`: what they
//! make, read and compare, a pointer to a slice by the layout of its elements.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;
use super::super::types::boxed::boxed_mutable_reference;
use super::super::types::is_bigint;
use super::pointers::Addressed;

impl<'a> TsCodegen<'_, 'a> {
    /// The layout of the elements of the slice the pointer of type `pointer` points at, the next
    /// of `elements`: a shared slice is a view of its elements where the crate reads the address
    /// of one, made so by generating it again, and any other may be a copy of them.
    pub(super) fn slice_pointer_layout(
        &self,
        pointer: Option<&Type>,
        elements: &mut std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if let Some(Type::RawPointer {
            mutable: false,
            pointee,
        }) = pointer
        {
            self.address_read(pointee);
            if !self.addressed.own().holds(pointee) {
                self.unplaced(pointee, span);
            }
        }
        let layout = elements.next();
        if layout.is_none() {
            self.error(
                span,
                "rydshift: the address of a slice without the layout of its elements",
            );
        }
        layout
    }

    /// The address of the slice the pointer `value` of type `pointer` points at, as a `usize`
    /// is held.
    fn slice_pointer_address(
        &self,
        value: JsExpression<'a>,
        pointer: Option<&Type>,
        elements: &mut std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let layout = self.slice_pointer_layout(pointer, elements, span)?;
        let member = if is_bigint(IntType::Usize, self.program.integers) {
            "sliceLayoutAddress"
        } else {
            "sliceLayoutAddressNumber"
        };
        Some(self.js.call(
            self.runtime_member(RuntimeValue::Ptr, member),
            [value, layout],
        ))
    }

    /// A standard function on raw pointers, `function`, of `arguments` written as `values`, whose
    /// call is of type `output`, with the layouts of the elements of the slices it points at.
    pub(crate) fn pointer_call(
        &self,
        function: MemFunction,
        (arguments, layouts): (&[&Expression], Option<LayoutSite>),
        output: &Type,
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let mut elements = self.site_layouts(layouts, span).into_iter();
        let first = arguments.first().map(|argument| &argument.ty);
        let pointee = |ty: Option<&Type>| {
            if let Some(Type::RawPointer { pointee, .. }) = ty {
                Some(pointee.as_ref().clone())
            } else {
                None
            }
        };
        match function {
            MemFunction::PointerNull => js.null(),
            // The pointer at text's first byte, which lies where the text does.
            MemFunction::TextPointer => {
                // Its first byte lies where the text does, once the crate places its text.
                if !self.places_pieces() {
                    self.addresses
                        .borrow_mut()
                        .through(Type::Str, Type::Int(IntType::U8));
                }
                match values.next() {
                    Some(text) => js.call(
                        self.runtime_member(RuntimeValue::Ptr, "textFirstByte"),
                        [text],
                    ),
                    None => self.rejected(span, "rydshift: `as_ptr` without its text"),
                }
            }
            // The pointer at a slice's first element: the reference to its place, or the object
            // where the elements are objects; where it has none, at where it would lie.
            MemFunction::ElementsPointer => {
                let (Some(slice), Some(element), Some(receiver)) =
                    (values.next(), pointee(Some(output)), arguments.first())
                else {
                    return self.rejected(span, "rydshift: `as_ptr` without its slice");
                };
                // A shared slice is a view of the elements where the crate reads the address of
                // one, made so by generating it again; any other may be a copy.
                if let Type::Reference {
                    mutable: false,
                    pointee,
                } = &receiver.ty
                    && matches!(pointee.as_ref(), Type::Slice(_))
                {
                    self.address_read(pointee);
                    if !self.addressed.own().holds(pointee) {
                        self.unplaced(pointee, span);
                    }
                }
                let held = self.reference_is_boxed(&element);
                let member = if held {
                    "elementsPointer"
                } else {
                    "elementsObject"
                };
                let layout = elements.next().unwrap_or_else(|| js.undefined());
                let pointer = js.call(
                    self.runtime_member(RuntimeValue::Ptr, member),
                    [slice, layout]
                        .into_iter()
                        .chain(self.array_lying(receiver)),
                );
                // Where there is no first object, the pointer is an object of no type at where it
                // would lie, which Rust reads nothing through but its address.
                if held {
                    pointer
                } else {
                    js.as_type(pointer, self.compile_type(output))
                }
            }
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
            // What `Box::leak` and the pointer of its reference made, taken back: the `&mut` the
            // pointer is, and where the leak gave the value a cell of its own, what that holds.
            MemFunction::BoxFromRaw => {
                let (Some(pointer), Some(pointer_ty), Type::Std(StdType::Box, held)) =
                    (values.next(), first, output)
                else {
                    return self.rejected(span, "rydshift: `Box::from_raw` without its pointer");
                };
                let Some(held) = held.first() else {
                    return self.rejected(span, "rydshift: a box of no type");
                };
                let reference = self.pointer_referenced(
                    pointer,
                    None,
                    (
                        pointer_ty,
                        &Type::Reference {
                            mutable: true,
                            pointee: held.clone().into(),
                        },
                    ),
                    span,
                );
                if *held == Type::Unit {
                    // `()` is held as no value, which its box is.
                    reference
                } else if self.celled_box_type(output) {
                    js.call(
                        self.runtime_member(
                            RuntimeValue::Ptr,
                            if self.cell_of_object(held) {
                                "boxOfObject"
                            } else {
                                "boxFromRaw"
                            },
                        ),
                        [reference],
                    )
                } else if matches!(held, Type::Parameter(_) | Type::Projection { .. }) {
                    // Generic code's pointer is the `Ref` of a place or the object in it.
                    js.call(self.runtime(RuntimeValue::Deref), [reference])
                } else if boxed_mutable_reference(held, self.index) {
                    js.member(reference, "v")
                } else {
                    js.as_type(reference, self.compile_type(output))
                }
            }
            MemFunction::PointerAsRef => match (values.next(), output) {
                (Some(pointer), Type::Std(StdType::Option, held)) if held.len() == 1 => {
                    let read = match held.first() {
                        Some(Type::Reference {
                            mutable: false,
                            pointee,
                            // A reference the crate reads the address of is the `Ref` the pointer is.
                        }) if self.reference_is_boxed(pointee)
                            && !self.addressed_pointee(pointee) =>
                        {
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
                // A pointer to a slice erased of its type keeps where its first element lies.
                (Some(pointer), Some(from))
                    if matches!(pointee(Some(from)), Some(Type::Slice(_)))
                        && matches!(pointee(Some(output)), Some(Type::Unit)) =>
                {
                    let Some(layout) = self.slice_pointer_layout(first, &mut elements, span) else {
                        return js.undefined();
                    };
                    js.call(
                        self.runtime_member(RuntimeValue::Ptr, "sliceErased"),
                        [pointer, layout],
                    )
                }
                (Some(pointer), Some(from)) => self.pointer_cast(pointer, from, output, span),
                _ => self.rejected(span, "rydshift: a pointer cast without its pointer"),
            },
            MemFunction::PointerAddress => match (values.next(), pointee(first)) {
                (Some(pointer), Some(Type::Slice(_))) => {
                    let Some(address) =
                        self.slice_pointer_address(pointer, first, &mut elements, span)
                    else {
                        return js.undefined();
                    };
                    self.cast(address, &Type::Int(IntType::Usize), output, span)
                }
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
                // Pointers to slices are equal where they start at one address and are as long.
                if matches!(pointee, Type::Slice(_)) {
                    let Some(layout) = self.slice_pointer_layout(first, &mut elements, span) else {
                        return js.undefined();
                    };
                    return js.call(
                        self.runtime_member(RuntimeValue::Ptr, "sliceEq"),
                        [left, right, layout],
                    );
                }
                let member = match self.addressed(&pointee, span) {
                    // Pointers to text are equal where they start at one address and are as long.
                    Some(Addressed::Thin) if matches!(pointee, Type::Str) => "textEq",
                    Some(Addressed::Thin) => "eq",
                    Some(Addressed::Object) => "dynEq",
                    Some(Addressed::Callable) => "callableEq",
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
                let mut address = |value, pointer: Option<&Type>, pointee: &Type| {
                    if matches!(pointee, Type::Slice(_)) {
                        return self.slice_pointer_address(value, pointer, &mut elements, span);
                    }
                    let member = match self.addressed(pointee, span)? {
                        Addressed::Thin | Addressed::Callable => "address",
                        Addressed::Object => "dynAddress",
                    };
                    Some(js.call(self.runtime_member(RuntimeValue::Ptr, member), [value]))
                };
                let left = address(left, first, &left_pointee);
                let right = address(right, second, &right_pointee);
                match (left, right) {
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
}
