//! `std::mem`: a value forgotten or dropped where the call is, and places replaced and swapped
//! through Swift `inout`. A mutable reference to an object of the runtime's is the object,
//! whose contents are what is replaced, and one generic code holds is a `MutRef`, which replaces
//! what it reaches.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::items::adts::DISCRIMINANT;
use crate::runtime::Runtime;
use crate::swift::{Cast, Expression as SwiftExpression, Literal, Statement};
use crate::types::{mutable_reference_is_object, replaceable};

/// What a place is replaced with: the value given, or the default of its type.
#[derive(Clone, Copy)]
enum Replacement<'ir> {
    Given,
    Default(&'ir Call),
}

/// What a mutable reference refers to, and whether the reference is the object itself.
enum Referred<'ir> {
    /// A Swift place handed to the runtime `inout`.
    Place(&'ir Type),
    /// What replaces and swaps its own contents: an object of the runtime's, or the `MutRef`
    /// generic code holds a `&mut` of a type parameter as, which may reach one.
    Object,
}

impl<'ir> Lowering<'ir, '_> {
    pub(crate) fn mem_call(
        &mut self,
        function: MemFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let unit = SwiftExpression::Tuple(Vec::new());
        match function {
            // A `MaybeUninit` is an optional that holds its value once one is written into it,
            // and no code reads it before then.
            MemFunction::MaybeUninitUninit => Some(SwiftExpression::Typed {
                literal: Literal::Nil,
                ty: self.ty(ty, span)?,
            }),
            // What is forgotten is moved into the call and never dropped.
            MemFunction::Forget => {
                let value = self.one(arguments, span, out)?;
                discard(value, out);
                Some(unit)
            }
            MemFunction::Drop => {
                let [argument] = arguments else {
                    self.module
                        .error(span, "rydshift: `drop` of other than one value");
                    return None;
                };
                let value = self.value(argument, out)?;
                if !self.module.has_glue(&argument.ty, span)? {
                    discard(value, out);
                    return Some(unit);
                }
                let held = self.spill_typed(value, &argument.ty, span, out)?;
                out.extend(self.module.drop_value(&argument.ty, held, span)?);
                Some(unit)
            }
            MemFunction::Replace => self.replace(arguments, Replacement::Given, span, out),
            MemFunction::Take => self.replace(arguments, Replacement::Default(call), span, out),
            MemFunction::Swap => {
                let Some(target) = arguments.first() else {
                    self.module
                        .error(span, "rydshift: a swap without its places");
                    return None;
                };
                match self.referred(&target.ty, span)? {
                    // Each place is handed to the runtime's swap `inout`.
                    Referred::Place(_) => {
                        let passed = self.passed_arguments(&[true, true], arguments, span, out)?;
                        let called = Runtime::Memory
                            .value()
                            .member("swap")
                            .call(passed.values.clone());
                        if passed.deferred.is_empty() {
                            out.push(Statement::Expression(called));
                        } else {
                            self.finish_passed(passed.deferred, called, &Type::Unit, span, out)?;
                        }
                    }
                    Referred::Object => {
                        let mut values = self.operands(arguments.iter(), out)?.into_iter();
                        let (Some(first), Some(second)) = (values.next(), values.next()) else {
                            self.module
                                .error(span, "rydshift: a swap without its places");
                            return None;
                        };
                        out.push(Statement::Expression(
                            first.member("swap").call_labelled("with", second),
                        ));
                    }
                }
                Some(unit)
            }
            // An enum of the crate's holds its discriminant, which `Discriminant` wraps.
            MemFunction::Discriminant => {
                let value = self.one(arguments, span, out)?;
                if !matches!(
                    arguments
                        .first()
                        .map(|argument| argument.ty.peel_references()),
                    Some(Type::Adt(..))
                ) {
                    let Some(site) = call.layouts else {
                        self.module.error(
                            span,
                            "rydshift: `mem::discriminant` without its type layout",
                        );
                        return None;
                    };
                    let layout = self.module.handed_layout_kind(site, span)?;
                    return Some(
                        SwiftExpression::TypeName(layout)
                            .member("discriminant")
                            .member("of")
                            .call(vec![value]),
                    );
                }
                Some(
                    Runtime::Discriminant
                        .value()
                        .call(vec![value.member(DISCRIMINANT)]),
                )
            }
            MemFunction::PointerNull
            | MemFunction::PointerEq
            | MemFunction::PointerAddressEq
            | MemFunction::PointerIsNull
            | MemFunction::PointerAsRef
            | MemFunction::PointerCast
            | MemFunction::PointerAddress
            | MemFunction::ElementsPointer
            | MemFunction::TextPointer
            | MemFunction::CounterIntoRaw
            | MemFunction::CounterFromRaw
            | MemFunction::BoxFromRaw => {
                self.pointer_call((function, call.layouts), arguments, ty, span, out)
            }
            MemFunction::FunctionAddressEq => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let (Some(left), Some(right)) = (values.next(), values.next()) else {
                    self.module.error(
                        span,
                        "rydshift: `ptr::fn_addr_eq` without two function pointers",
                    );
                    return None;
                };
                let (Some(left_ty), Some(right_ty)) = (arguments.first(), arguments.get(1)) else {
                    self.module.error(
                        span,
                        "rydshift: `ptr::fn_addr_eq` without two function pointers",
                    );
                    return None;
                };
                Some(crate::body::operators::infix(
                    "==",
                    self.function_address(left, &left_ty.ty, span)?,
                    self.function_address(right, &right_ty.ty, span)?,
                ))
            }
            // Reading what was never written is what Rust's code makes sure it never does.
            MemFunction::MaybeUninitAssume => Some(SwiftExpression::Forced(Box::new(
                self.one(arguments, span, out)?,
            ))),
            // A `ManuallyDrop` is the value it holds, whose glue its type keeps from running, and
            // an `UnsafeCell` and a borrow of one are the value and the borrow of it.
            MemFunction::ManuallyDrop | MemFunction::UnsafeCell => self.one(arguments, span, out),
            // A `MaybeUninit` is the optional of its value, which an expression read in place
            // takes only where its type is written.
            MemFunction::MaybeUninitNew => Some(SwiftExpression::Cast {
                value: Box::new(self.one(arguments, span, out)?),
                ty: self.ty(ty, span)?,
                cast: Cast::Up,
            }),
        }
    }

    /// `replace` and `take`: what the place held, which then holds the replacement.
    fn replace(
        &mut self,
        arguments: &'ir [Expression],
        replacement: Replacement<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(target) = arguments.first() else {
            self.module
                .error(span, "rydshift: a replacement without its place");
            return None;
        };
        match self.referred(&target.ty, span)? {
            // The place is handed to the runtime `inout`, and what replaces it after: given, or
            // made by the witness of `Default`, which may panic.
            Referred::Place(pointee) => {
                let passed = self.passed_arguments(&[true, false], arguments, span, out)?;
                let mut values = passed.values.clone();
                let called = match replacement {
                    Replacement::Given => Runtime::Memory.value().member("replace").call(values),
                    Replacement::Default(call) => {
                        let Some(proof) = call.proofs.first() else {
                            self.module
                                .error(span, "rydshift: `take` without the `Default` it makes");
                            return None;
                        };
                        values.push(SwiftExpression::Metatype(
                            self.module.witness_type(proof, span)?,
                        ));
                        Runtime::Memory.value().member("take").call(values).tried()
                    }
                };
                self.finish_passed(passed.deferred, called, pointee, span, out)
            }
            // A vector, a string, a box or a generic place replaces its own contents.
            Referred::Object => {
                let mut values = self.operands(arguments.iter(), out)?.into_iter();
                let Some(place) = values.next() else {
                    self.module
                        .error(span, "rydshift: a replacement without its place");
                    return None;
                };
                let replacement = match replacement {
                    Replacement::Given => {
                        let Some(given) = values.next() else {
                            self.module
                                .error(span, "rydshift: a replacement without what replaces");
                            return None;
                        };
                        given
                    }
                    Replacement::Default(call) => {
                        let Some(proof) = call.proofs.first() else {
                            self.module
                                .error(span, "rydshift: `take` without the `Default` it makes");
                            return None;
                        };
                        self.witness(proof, span)?
                            .member("default")
                            .call(Vec::new())
                            .tried()
                    }
                };
                Some(place.member("replace").call_labelled("with", replacement))
            }
        }
    }

    /// What the mutable reference `ty` refers to, where `std::mem` can replace it.
    fn referred(&self, ty: &'ir Type, span: SpanId) -> Option<Referred<'ir>> {
        let Type::Reference {
            mutable: true,
            pointee,
        } = ty
        else {
            self.module.error(
                span,
                "rydshift: a place to replace that is no mutable reference",
            );
            return None;
        };
        // What a type parameter's or a projection's value is, generic code does not know: its
        // `MutRef`, which a `&mut` of one always is, replaces it as the place it reaches does.
        if matches!(&**pointee, Type::Parameter(_) | Type::Projection { .. }) {
            return Some(Referred::Object);
        }
        if !mutable_reference_is_object(pointee) {
            return Some(Referred::Place(pointee));
        }
        if replaceable(pointee) {
            return Some(Referred::Object);
        }
        // What else a `&mut` is the object of is a trait object, which `std::mem` takes no place of:
        // what it moves is sized.
        self.module.error(
            span,
            "rydshift: `std::mem` of a place of a trait object, which is unsized",
        );
        None
    }
}

/// `_ = value`: evaluated for its effects.
fn discard(value: SwiftExpression, out: &mut Vec<Statement>) {
    out.push(Statement::Assign {
        target: SwiftExpression::name("_"),
        value,
    });
}
