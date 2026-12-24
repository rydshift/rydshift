//! The codec of a value that crosses as bytes, to an island or in a worker's message, as an
//! expression: a member of the runtime's `Island` namespace for a value it knows, and for a
//! tuple, a struct or an enum the codec written out in place over the codecs of its parts.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use oxc_span::SPAN;
use rydshift_ir::adt::Adt;
use rydshift_ir::call::{ConstArgument, Proof, TraitId};
use rydshift_ir::island::home::Scalar;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;
use super::super::runtime::island_codecs::{CodecMethod, codec};
use super::super::runtime::types::RuntimeType;

pub(crate) mod records;

/// Where a value crosses: to the program's island, whose Rust half of each codec is fixed, or in
/// a worker's message, read back by the program itself with the records `Message` holds for
/// what its collections keep.
#[derive(Clone, Copy)]
pub(crate) enum Crossing<'p> {
    Island,
    Message(&'p [Proof]),
}

/// A parameter whose type is whatever it is handed to says.
pub(super) fn untyped<'a>(name: &str) -> JsParam<'a> {
    JsParam {
        name: name.to_owned(),
        ty: None,
        optional: false,
    }
}

#[derive(Clone, Copy)]
struct WireRecord<'ir> {
    adt: &'ir Adt,
    arguments: &'ir [Type],
    constants: &'ir [ConstArgument],
    crossing: Crossing<'ir>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn island_member(&self, member: IslandMember) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Island, member.as_str())
    }

    /// `<codec>.<method>(arguments)`.
    pub(super) fn codec_call(
        &self,
        codec: JsExpression<'a>,
        method: CodecMethod,
        arguments: impl IntoIterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js
            .call(self.js.member(codec, method.as_str()), arguments)
    }

    pub(super) fn uncrossed(
        &self,
        span: SpanId,
        crossing: Crossing<'_>,
        what: &str,
    ) -> JsExpression<'a> {
        self.rejected(
            span,
            match crossing {
                Crossing::Island => {
                    format!("rydshift: {what} was selected to cross to an island, and has no codec")
                }
                Crossing::Message(_) => {
                    format!("rydshift: {what} is part of a worker's message, and has no codec")
                }
            },
        )
    }

    /// The codec of the scalar `scalar`.
    pub(super) fn scalar_wire(&self, scalar: Scalar) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Island, codec(scalar, self.program.integers))
    }

    /// The codec of a value of type `ty` that crosses to the island.
    pub(crate) fn wire(&self, ty: &Type, span: SpanId) -> JsExpression<'a> {
        self.crossing_wire(ty, Crossing::Island, span)
    }

    /// The codec of a value of type `ty` in a worker's message, whose collections keep the
    /// records `proofs` names.
    pub(crate) fn message_wire(
        &self,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        self.crossing_wire(ty, Crossing::Message(proofs), span)
    }

    /// The codec of a value of type `ty` that crosses where `crossing` says.
    pub(super) fn crossing_wire(
        &self,
        ty: &Type,
        crossing: Crossing<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some(scalar) = Scalar::of(ty) {
            return self.scalar_wire(scalar);
        }
        // A value of a slot crosses as its entry, by the holder of the slot's values.
        let held = self
            .slot_codecs
            .borrow()
            .iter()
            .find(|(slot, _, _)| slot == ty)
            .map(|(_, holder, member)| (holder.clone(), *member));
        if let Some((holder, member)) = held {
            self.codec_scoped.set(true);
            return self.js.member(self.js.ident(&holder), member);
        }
        match ty {
            Type::Unit => self.island_member(IslandMember::Unit),
            Type::Str => self.island_member(IslandMember::Text),
            // A reference whose place the crate keeps is its `Ref`, and text crosses with where
            // it lies. The type it refers to tells the one the island gives back among those lent
            // where its value starts (`held-wires.ts`).
            Type::Reference {
                mutable: false,
                pointee,
            } if self.addressed_pointee(pointee) => {
                if **pointee == Type::Str {
                    return self.island_member(IslandMember::PlacedText);
                }
                let borrowed = if matches!(crossing, Crossing::Island) && self.holds_shared(pointee)
                {
                    self.js.call(
                        self.island_member(IslandMember::Lending),
                        [self.crossing_wire(pointee, crossing, span)],
                    )
                } else {
                    self.crossing_wire(pointee, crossing, span)
                };
                self.js.call(
                    self.island_member(IslandMember::Addressed),
                    [borrowed, self.js.string(&format!("{pointee:?}"))],
                )
            }
            // What is borrowed crosses as what it borrows, and an allocation shared with an
            // island inside it is lent for the call.
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(crossing, Crossing::Island) && self.holds_shared(pointee) => {
                let lending = self.js.call(
                    self.island_member(IslandMember::Lending),
                    [self.crossing_wire(pointee, crossing, span)],
                );
                self.referring_wire(lending, pointee)
            }
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(crossing, Crossing::Island) => {
                self.referring_wire(self.crossing_wire(pointee, crossing, span), pointee)
            }
            Type::Reference {
                mutable: false,
                pointee,
            } => self.crossing_wire(pointee, crossing, span),
            // An answer that refers into what the call lent to change is where it refers.
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(crossing, Crossing::Island)
                && let Some(placed) = self.placed_wire(pointee) =>
            {
                // The runtime finds the place without its type, which is the reference's.
                JsExpression::new_ts_as_expression(
                    SPAN,
                    placed,
                    self.runtime_type_with_arguments(
                        RuntimeType::Wire,
                        vec![self.compile_type(ty)],
                    ),
                    &self.js,
                )
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(crossing, Crossing::Island) => {
                let codec = self.crossing_wire(pointee, crossing, span);
                // A value that stays in the island is changed where it is: its handle is all
                // that crosses, and in a cell the place that holds it.
                if self.stays_in_island(pointee) {
                    return self
                        .js
                        .call(self.island_member(IslandMember::ChangingKept), [codec]);
                }
                let member = match &**pointee {
                    Type::Slice(_) => IslandMember::ChangingSlice,
                    _ if self.reference_is_boxed(pointee) => IslandMember::Changing,
                    // A vector keeps its capacity beside it, which the island may have grown.
                    Type::Std(StdType::Vec, _) => IslandMember::ChangingVec,
                    _ => IslandMember::ChangingObject,
                };
                self.js.call(self.island_member(member), [codec])
            }
            // A slice of values that stay in the island is lent where they are.
            Type::Slice(element) if self.stays_in_island(element) => match crossing {
                Crossing::Island => self.island_member(IslandMember::HandleElements),
                Crossing::Message(_) => {
                    self.uncrossed(span, crossing, "a slice of values that stay in an island")
                }
            },
            // A box owns its slice, whose elements cross as a vector's do.
            Type::Std(StdType::Box, arguments)
                if let Some(Type::Slice(element)) = arguments.first()
                    && self.stays_in_island(element) =>
            {
                self.js.call(
                    self.island_member(IslandMember::Vec),
                    [self.crossing_wire(element, crossing, span)],
                )
            }
            Type::Slice(element) => self.js.call(
                self.island_member(IslandMember::Vec),
                [self.crossing_wire(element, crossing, span)],
            ),
            // An array of a length generic code is handed or computes crosses at that length.
            Type::Array { element, length } => match self.array_length(length, span) {
                Some(length) => self.js.call(
                    self.island_member(IslandMember::Array),
                    [self.crossing_wire(element, crossing, span), length],
                ),
                None => self.js.undefined(),
            },
            Type::Std(standard, arguments) => {
                self.standard_wire(*standard, ty, arguments, crossing, span)
            }
            Type::Tuple(fields) => self.tuple_wire(ty, fields, crossing, span),
            Type::Adt(symbol, _, _) => match self.index.adt(*symbol) {
                Some(adt) => self.record_wire(ty, adt, crossing, span),
                None => self.uncrossed(span, crossing, "a type no crate of the program declares"),
            },
            // A type the item is handed the codec of, for the messages of a worker it spawns.
            Type::Parameter(_) | Type::Projection { .. }
                if matches!(crossing, Crossing::Message(_))
                    && self.handed_codec(ty, span).is_some() =>
            {
                match self.handed_codec(ty, span) {
                    Some(codec) => self.js.member(codec, "wire"),
                    None => self.uncrossed(span, crossing, "a type parameter with no codec"),
                }
            }
            // A value of no value, which nothing that crosses holds.
            Type::Never => self.island_member(IslandMember::Never),
            // An error the island gives back a reference to stays where it is.
            Type::TraitObject(object)
                if matches!(crossing, Crossing::Island)
                    && object.trait_id == TraitId::Std(StdTrait::Error) =>
            {
                self.js.call(
                    self.island_member(IslandMember::IslandErrorObject),
                    [self.island_instance()],
                )
            }
            // A trait object in an allocation shared with the island is an object of either side.
            Type::TraitObject(_) if matches!(crossing, Crossing::Island) => {
                self.shared_object_wire(ty, span)
            }
            // A trait object crosses as the key of the place it was made at, then its value.
            Type::TraitObject(_) if matches!(crossing, Crossing::Message(_)) => self.js.call_typed(
                self.island_member(IslandMember::DynObject),
                vec![self.compile_type(ty)],
                [],
            ),
            // A function crosses as the key the program registered it under.
            Type::Function { .. } if matches!(crossing, Crossing::Message(_)) => {
                self.js.call_typed(
                    self.island_member(IslandMember::FunctionValue),
                    vec![self.compile_type(ty)],
                    [],
                )
            }
            Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { mutable: true, .. }
            | Type::RawPointer { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.uncrossed(
                span,
                crossing,
                "a value of a type with no bytes to cross as",
            ),
        }
    }

    /// `Island.of<T>({ encode: (writer, value) => { ... }, decode: (reader) => ... })`: a
    /// codec written out in place, whose parts `encode` writes given the writer and the
    /// value, and whose value `decode` gives given the reader.
    fn written_wire(
        &self,
        ty: &Type,
        encode: impl FnOnce(&str, &str) -> Vec<Statement<'a>>,
        decode: impl FnOnce(&str) -> JsExpression<'a>,
        part: Option<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let writer = self.names.borrow_mut().fresh("writer");
        let value = self.names.borrow_mut().fresh("value");
        let reader = self.names.borrow_mut().fresh("reader");
        let part = part.map(|part| ("part".to_owned(), part));
        let codec = self.js.object(part.into_iter().chain([
            (
                CodecMethod::Encode.as_str().to_owned(),
                self.js.arrow(
                    vec![untyped(&writer), untyped(&value)],
                    None,
                    encode(&writer, &value),
                ),
            ),
            (
                CodecMethod::Decode.as_str().to_owned(),
                self.js.arrow_expr(vec![untyped(&reader)], decode(&reader)),
            ),
        ]));
        self.js.call_typed(
            self.island_member(IslandMember::Of),
            vec![self.compile_type(ty)],
            [codec],
        )
    }

    /// The statement that writes `part` with the codec of its type.
    fn write_part(
        &self,
        ty: &Type,
        crossing: Crossing<'_>,
        writer: &str,
        part: JsExpression<'a>,
        span: SpanId,
    ) -> Statement<'a> {
        self.js.expr_stmt(self.codec_call(
            self.crossing_wire(ty, crossing, span),
            CodecMethod::Encode,
            [self.js.ident(writer), part],
        ))
    }

    fn read_part(
        &self,
        ty: &Type,
        crossing: Crossing<'_>,
        reader: &str,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.codec_call(
            self.crossing_wire(ty, crossing, span),
            CodecMethod::Decode,
            [self.js.ident(reader)],
        )
    }

    /// A tuple is an array of its fields, each written in order.
    fn tuple_wire(
        &self,
        ty: &Type,
        fields: &[Type],
        crossing: Crossing<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let part = self.record_part(|| {
            vec![(
                None,
                fields
                    .iter()
                    .enumerate()
                    .map(|(index, field)| {
                        (index.to_string(), self.crossing_wire(field, crossing, span))
                    })
                    .collect(),
            )]
        });
        self.written_wire(
            ty,
            |writer, value| {
                fields
                    .iter()
                    .enumerate()
                    .map(|(index, field)| {
                        let part = self.js.member(self.js.ident(value), &index.to_string());
                        self.write_part(field, crossing, writer, part, span)
                    })
                    .collect()
            },
            |reader| {
                self.js.array(
                    fields
                        .iter()
                        .map(|field| self.read_part(field, crossing, reader, span)),
                )
            },
            part,
        )
    }
}
