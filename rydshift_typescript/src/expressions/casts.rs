//! Rust numeric casts.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{FloatType, IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::crossing::CrossingMethod;
use super::super::runtime::integer::IntMethod;
use super::super::runtime::javascript::{
    AdtField, CastSource, JavaScriptGlobal, MathMethod, ReferenceField,
};
use super::super::runtime::methods::FloatMethod;
use super::super::runtime::scalars::CharMethod;
use super::super::runtime::vec::VecMethod;
use super::super::types::{is_bigint, is_hybrid};
use super::held_casts::made_by_new;
use crate::calls::once::once_namespace;
use crate::decisions::IntegerHolding;
use crate::decisions::Single;
use crate::runtime::collection_method::collection_member;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::collection_method::CollectionOperation;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn cast_source(&self, from: &Type, span: SpanId) -> Option<CastSource> {
        let source = match from.peel_references() {
            Type::Bool => CastSource::Bool,
            Type::Char => CastSource::Char,
            Type::Int(int) => match int {
                IntType::I8 => CastSource::I8,
                IntType::I16 => CastSource::I16,
                IntType::I32 => CastSource::I32,
                IntType::I64 => CastSource::I64,
                IntType::I128 => CastSource::I128,
                IntType::Isize => CastSource::Isize,
                IntType::U8 => CastSource::U8,
                IntType::U16 => CastSource::U16,
                IntType::U32 => CastSource::U32,
                IntType::U64 => CastSource::U64,
                IntType::U128 => CastSource::U128,
                IntType::Usize => CastSource::Usize,
            },
            Type::Float(FloatType::F32) => CastSource::F32,
            Type::Float(FloatType::F64) => CastSource::F64,
            Type::Unit
            | Type::Never
            | Type::Str
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => {
                self.error(span, "rydshift: cast from this type is not generated");
                return None;
            }
        };
        Some(source)
    }

    /// `From::from` between standard types, by the impl `impls` select: `value` of type `from`
    /// as a `to`.
    pub(crate) fn converted(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let value = match self.non_zero_converted(value, from, to, span) {
            Ok(converted) => return converted,
            Err(value) => value,
        };
        let value = match self.path_converted(value, from, to, impls, span) {
            Ok(converted) => return converted,
            Err(value) => value,
        };
        let value = match self.c_str_converted(value, from, to) {
            Ok(converted) => return converted,
            Err(value) => value,
        };
        let value = match self.boxed_text_converted(value, from, to) {
            Ok(converted) => return converted,
            Err(value) => value,
        };
        let source = from.peel_references();
        let target = to.peel_references();
        let value = match self.object_string_converted(value, from, to) {
            Ok(converted) => return converted,
            Err(value) => value,
        };
        let value = if self.reads_string_object(source, target) {
            self.text_of(value, from)
        } else {
            value
        };
        // A `&mut str` lent by a string held as an object is read for the text it lends.
        let value = if matches!(from, Type::Reference { mutable: true, pointee } if **pointee == Type::Str)
            && self.reference_is_boxed(&Type::Str)
        {
            self.js.member(value, ReferenceField::Value.as_str())
        } else {
            value
        };
        let value = match self.owned_conversion(value, from, to, impls, layouts, span) {
            Ok(converted) => return converted,
            Err(value) => value,
        };
        let value = if matches!(from, Type::Reference { pointee, .. } if matches!(**pointee, Type::Std(StdType::String, _)))
            && matches!(target, Type::Std(StdType::String, _))
        {
            self.js.call(self.runtime(RuntimeValue::Deref), [value])
        } else {
            value
        };
        // Every type is made from itself, and text from text.
        if target == source || matches!(target, Type::Std(StdType::String, _)) {
            return value;
        }
        let value = match self.net_converted(value, source, target) {
            Ok(converted) => return converted,
            Err(value) => value,
        };
        // A buffer filled from its start is made of the slice it lends, initialized or not, or
        // of what a cursor has not filled.
        if let Type::Std(StdType::BorrowedBuf, _) = target {
            let member = if let Type::Slice(element) = source {
                if matches!(element.as_ref(), Type::Std(StdType::MaybeUninit, _)) {
                    Some("fromUninit")
                } else {
                    Some("fromInit")
                }
            } else if let Type::Std(StdType::BorrowedCursor, _) = source {
                Some("fromCursor")
            } else {
                None
            };
            if let Some(member) = member {
                return self.js.call(
                    self.runtime_member(RuntimeValue::BorrowedBuf, member),
                    [value],
                );
            }
        }
        // What owns a descriptor is made of another that does as it is.
        if owns_descriptor(target) && owns_descriptor(source) {
            return value;
        }
        // A child's stream is made of a descriptor the program holds.
        if matches!(target, Type::Std(StdType::Process(ProcessType::Stdio), _))
            && let Some(member) = stream_maker(source)
        {
            return self
                .js
                .call(self.runtime_member(RuntimeValue::Process, member), [value]);
        }
        if let Type::Std(made @ (StdType::Waker | StdType::LocalWaker | StdType::RawWaker), _) =
            target
            && let Type::Std(StdType::Rc, held) = source
        {
            return self.shared_waker(*made, value, held.first(), impls, span);
        }
        // An error of a writer given back is its error, the writer dropped.
        if matches!(target, Type::Std(StdType::IoError, _))
            && let Type::Std(StdType::IntoInnerError, held) = source
        {
            let glue = held.first().and_then(|writer| self.drop_function(writer));
            return self.js.call(
                self.runtime_member(RuntimeValue::IntoInnerError, "intoError"),
                std::iter::once(value).chain(glue),
            );
        }
        if matches!(target, Type::Std(StdType::IoError, _))
            && matches!(source, Type::Std(StdType::IoErrorKind, _))
        {
            return self
                .js
                .call(self.runtime_member(RuntimeValue::Io, "fromKind"), [value]);
        }
        if let Type::Std(std_type, parts) = target {
            let text = matches!(source, Type::Str | Type::Std(StdType::String, _))
                || matches!(source, Type::Std(StdType::Cow, held) if held.first() == Some(&Type::Str));
            if *std_type == StdType::Box
                && text
                && matches!(
                    parts.first(),
                    Some(Type::TraitObject(object))
                        if object.trait_id == TraitId::Std(StdTrait::Error)
                )
            {
                // The `From` that boxes the text carries the layout of the `String` it holds.
                let made = impls
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::From))
                    .and_then(|proof| proof.layouts);
                let text = if matches!(source, Type::Std(StdType::Cow, _)) {
                    self.js
                        .call(self.runtime_member(RuntimeValue::Cow, "intoText"), [value])
                } else {
                    value
                };
                return self.text_error(text, made, span);
            }
            // An exit code is the status it holds.
            if *std_type == StdType::ExitCode && matches!(source, Type::Int(IntType::U8)) {
                return value;
            }
            let made_from_part = parts.first() == Some(source);
            if *std_type == StdType::Box && made_from_part {
                if self.celled_box(source) {
                    return self
                        .js
                        .call(self.runtime_member(RuntimeValue::Ptr, "boxedCell"), [value]);
                }
                return value;
            }
            // A box gives up what it holds to the `Rc` or `Arc` made of it, a cell its value.
            if *std_type == StdType::Rc
                && let Type::Std(StdType::Box, boxed) = source
                && let Some(held) = boxed.first()
                && parts.first() == Some(held)
            {
                let value = if self.celled_box_type(source) {
                    self.js.call(self.runtime(RuntimeValue::Deref), [value])
                } else {
                    value
                };
                return self.held_made(StdType::Rc, held, value);
            }
            if *std_type == StdType::Option && made_from_part {
                return self.js.call(self.runtime(RuntimeValue::Some), [value]);
            }
            // A cell written once is made holding the value.
            if made_from_part
                && let Some(namespace) = once_namespace(*std_type)
                && matches!(std_type, StdType::OnceCell | StdType::OnceLock)
            {
                return self
                    .js
                    .call(self.runtime_member(namespace, "from"), [value]);
            }
            if made_from_part && made_by_new(*std_type) {
                return self.held_made(*std_type, source, value);
            }
            if *std_type == StdType::Poll && made_from_part {
                return self.js.object([
                    (
                        AdtField::Tag.as_str().to_string(),
                        self.js.string(TaggedVariant::PollReady.tag()),
                    ),
                    ("0".to_string(), value),
                ]);
            }
            // A boxed slice is the elements a vector or an array gives up.
            if *std_type == StdType::Box
                && let Some(Type::Slice(element)) = parts.first()
                && (matches!(source, Type::Std(StdType::Vec, held) if held.first() == Some(element.as_ref()))
                    || matches!(source, Type::Array { element: held, .. } if held == element))
            {
                return value;
            }
            if *std_type == StdType::Vec {
                // A boxed slice hands over its buffer.
                if matches!(source, Type::Std(StdType::Box, held) if matches!(held.first(), Some(Type::Slice(_))))
                {
                    return self.made_vec(value, layouts, span);
                }
                // A deque or a heap hands over its elements in its own buffer.
                let collection = match source {
                    Type::Std(StdType::VecDeque, _) => Some(RuntimeValue::VecDeque),
                    Type::Std(StdType::BinaryHeap, _) => Some(RuntimeValue::BinaryHeap),
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Reference { .. }
                    | Type::RawPointer { .. }
                    | Type::Tuple(_)
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Host(_)
                    | Type::Adt(..)
                    | Type::Std(_, _)
                    | Type::Parameter(_)
                    | Type::Projection { .. } => None,
                };
                if let Some(namespace) = collection {
                    return self.js.call(
                        self.runtime_member(
                            namespace,
                            collection_member(CollectionOperation::IntoVec),
                        ),
                        [value],
                    );
                }
                let method = if matches!(source, Type::Str | Type::Std(StdType::String, _)) {
                    VecMethod::FromStringBytes
                } else {
                    VecMethod::From
                };
                let made = self.js.call(
                    self.runtime_member(RuntimeValue::Vec, method.as_str()),
                    [value],
                );
                // One made of an array or a slice has room for exactly what it holds.
                return self.made_vec(made, layouts, span);
            }
        }
        self.cast(value, from, to, span)
    }

    pub(crate) fn cast(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        if from == to {
            return value;
        }
        if matches!(from, Type::RawPointer { .. }) {
            return self.pointer_cast(value, from, to, span);
        }
        // JavaScript exposes no code address, so the runtime assigns each function object a
        // stable nonzero pointer-sized identity before ordinary integer truncation.
        if matches!(from, Type::Function { .. }) && matches!(to, Type::Int(_)) {
            let member = if is_bigint(IntType::Usize, self.program.integers) {
                "functionAddress"
            } else {
                "functionAddressNumber"
            };
            let address = self
                .js
                .call(self.runtime_member(RuntimeValue::Mem, member), [value]);
            return self.cast(address, &Type::Int(IntType::Usize), to, span);
        }
        // An enum is cast through its discriminant, a value of its `repr`.
        if matches!(from.peel_references(), Type::Adt(..)) {
            return match self.discriminant(value, from, span) {
                Some((discriminant, int)) => self.cast(discriminant, &Type::Int(int), to, span),
                None => self.js.undefined(),
            };
        }
        let Some(source) = self.cast_source(from, span) else {
            return self.js.undefined();
        };
        let numbers = self.program.integers == IntegerHolding::Number;
        let wide = |int: IntType| {
            is_bigint(int, IntegerHolding::Exact) || is_hybrid(int, IntegerHolding::Exact)
        };
        match to {
            // Where every integer is a number, one that holds each value of the other is that
            // number, and any other wide one is cast as the runtime holds it and rounded, as
            // anything past 2^53 is: a cast never panics.
            Type::Int(int) if numbers && wide(*int) => {
                if matches!(from.peel_references(), Type::Int(held) if !wide(*held)
                    && (int.is_signed() || !held.is_signed()))
                {
                    return value;
                }
                let exact = self.js.call(
                    self.runtime_member(
                        RuntimeValue::of_int(*int, IntegerHolding::Exact),
                        IntMethod::Cast.as_str(),
                    ),
                    [value, self.js.string(source.as_str())],
                );
                self.js.call(
                    self.runtime_member(
                        RuntimeValue::IntegerCrossing,
                        CrossingMethod::Rounded.as_str(),
                    ),
                    [exact],
                )
            }
            Type::Int(int) => self.js.call(
                self.int_method(*int, IntMethod::Cast),
                [value, self.js.string(source.as_str())],
            ),
            // An integer held as a `bigint` is rounded once, to the float it is cast to.
            Type::Float(target) if matches!(from.peel_references(), Type::Int(int) if is_bigint(*int, self.program.integers)) => {
                self.js.call(
                    self.runtime_member(
                        RuntimeValue::of_float(*target),
                        FloatMethod::FromBigInt.as_str(),
                    ),
                    [value],
                )
            }
            Type::Float(target) => {
                let number = match from.peel_references() {
                    Type::Int(int) if is_hybrid(*int, self.program.integers) => self
                        .js
                        .call(self.js.ident(JavaScriptGlobal::Number.as_str()), [value]),
                    Type::Float(_) | Type::Int(_) => value,
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Reference { .. }
                    | Type::RawPointer { .. }
                    | Type::Tuple(_)
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Host(_)
                    | Type::Adt(..)
                    | Type::Std(_, _)
                    | Type::Parameter(_)
                    | Type::Projection { .. } => self
                        .js
                        .call(self.js.ident(JavaScriptGlobal::Number.as_str()), [value]),
                };
                match target {
                    FloatType::F32 if self.decided().single == Single::Double => number,
                    FloatType::F32 => self.js.call(
                        self.js.member(
                            self.js.ident(JavaScriptGlobal::Math.as_str()),
                            MathMethod::Fround.as_str(),
                        ),
                        [number],
                    ),
                    FloatType::F64 => number,
                }
            }
            Type::Char if matches!(from.peel_references(), Type::Int(IntType::U8)) => self.js.call(
                self.runtime_member(RuntimeValue::Char, CharMethod::FromU8.as_str()),
                [value],
            ),
            Type::Unit
            | Type::RawPointer { .. }
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => {
                self.rejected(span, "rydshift: cast to this type is not generated")
            }
        }
    }
}

/// Whether a value of `ty` owns a descriptor, which the runtime holds as a file however it is held.
fn owns_descriptor(ty: &Type) -> bool {
    match ty {
        Type::Std(StdType::Fs(FsType::File), _) => true,
        Type::Std(StdType::Process(held), _) => {
            held.is_descriptor() && *held != ProcessType::BorrowedFd
        }
        _ => false,
    }
}

/// The runtime's function that makes a child's stream of a value of type `source`, where one does.
fn stream_maker(source: &Type) -> Option<&'static str> {
    let Type::Std(held, _) = source else {
        return None;
    };
    match held {
        _ if owns_descriptor(source) => Some("stdioFromFile"),
        StdType::Stdout => Some("stdioFromStdout"),
        StdType::Stderr => Some("stdioFromStderr"),
        _ => None,
    }
}
