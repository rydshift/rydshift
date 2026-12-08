//! The members of a crate's impl of `io::Read`, `io::BufRead` or `io::Seek` that it leaves to
//! Rust's defaults, each the runtime's default called with the impl's record, its count or position
//! given back as the program holds it; and its `read_buf`, Rust's default, which zeroes a buffer
//! that is not initialized and then reads into it. `Read`'s defaults take the record as it counts,
//! so a count past any buffer is the one it gave; the others take it counted as the runtime counts.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{IntType, Ty, Type, Tys};

use crate::TsCodegen;
use crate::calls::records::held::Counting;
use crate::decisions::IntegerHolding;
use crate::js::Param as JsParam;
use crate::runtime::RuntimeValue;
use crate::runtime::crossing::CrossingMethod;
use crate::runtime::trait_records::TraitMethod;
use crate::runtime::types::RuntimeType;

/// An operand of a default, by what Rust's signature takes.
#[derive(Clone, Copy)]
enum Operand {
    /// `buf: &mut [u8]`.
    Bytes,
    /// `buf: &mut Vec<u8>`.
    ByteVec,
    /// `buf: &mut String`.
    Text,
    /// `byte: u8`.
    Byte,
    /// `offset: i64`.
    Offset,
    /// `bufs: &mut [IoSliceMut]`.
    Buffers,
}

impl Operand {
    const fn name(self) -> &'static str {
        match self {
            Self::Bytes | Self::ByteVec | Self::Text => "buf",
            Self::Byte => "byte",
            Self::Offset => "offset",
            Self::Buffers => "buffers",
        }
    }

    fn ty(self) -> Type {
        let byte = Type::Int(IntType::U8);
        let borrowed = |pointee: Type| Type::Reference {
            mutable: true,
            pointee: Ty::new(pointee),
        };
        match self {
            Self::Bytes => borrowed(Type::Slice(Ty::new(byte))),
            Self::ByteVec => borrowed(Type::Std(StdType::Vec, Tys::new(vec![byte]))),
            Self::Text => borrowed(Type::Std(StdType::String, Tys::new(Vec::new()))),
            Self::Byte => byte,
            Self::Offset => Type::Int(IntType::I64),
            Self::Buffers => borrowed(Type::Slice(Ty::new(Type::Std(
                StdType::IoSliceMut,
                Tys::new(Vec::new()),
            )))),
        }
    }
}

/// What a default gives back of its own.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Given {
    Nothing,
    /// A `usize` count.
    Count,
    /// The count the impl's own method gave, as the program holds it.
    Held,
    /// A `u64` position.
    Position,
}

impl Given {
    /// The `io::Result` the default's signature gives.
    fn output(self) -> Type {
        io_result(match self {
            Self::Nothing => Type::Unit,
            Self::Count | Self::Held => Type::Int(IntType::Usize),
            Self::Position => Type::Int(IntType::U64),
        })
    }
}

/// `io::Result<value>`.
pub(super) fn io_result(value: Type) -> Type {
    Type::Std(
        StdType::Result,
        Tys::new(vec![
            value,
            Type::Std(StdType::IoError, Tys::new(Vec::new())),
        ]),
    )
}

/// A default of a trait of reading: the member, the runtime's function, its operands, and what it
/// gives.
type ReadDefault = (TraitMethod, &'static str, &'static [Operand], Given);

const READ: [ReadDefault; 4] = [
    (
        TraitMethod::ReadExact,
        "defaultReadExact",
        &[Operand::Bytes],
        Given::Nothing,
    ),
    (
        TraitMethod::ReadVectored,
        "defaultReadVectored",
        &[Operand::Buffers],
        Given::Held,
    ),
    (
        TraitMethod::ReadToEnd,
        "defaultReadToEnd",
        &[Operand::ByteVec],
        Given::Count,
    ),
    (
        TraitMethod::ReadToString,
        "defaultReadToString",
        &[Operand::Text],
        Given::Count,
    ),
];

const BUF_READ: [ReadDefault; 3] = [
    (
        TraitMethod::ReadUntil,
        "defaultReadUntil",
        &[Operand::Byte, Operand::ByteVec],
        Given::Count,
    ),
    (
        TraitMethod::SkipUntil,
        "defaultSkipUntil",
        &[Operand::Byte],
        Given::Count,
    ),
    (
        TraitMethod::ReadLine,
        "defaultReadLine",
        &[Operand::Text],
        Given::Count,
    ),
];

const SEEK: [ReadDefault; 3] = [
    (TraitMethod::Rewind, "defaultRewind", &[], Given::Nothing),
    (
        TraitMethod::StreamPosition,
        "defaultStreamPosition",
        &[],
        Given::Position,
    ),
    (
        TraitMethod::SeekRelative,
        "defaultSeekRelative",
        &[Operand::Offset],
        Given::Nothing,
    ),
];

impl<'a> TsCodegen<'_, 'a> {
    /// The defaults of `counting`, a trait of reading or seeking, that `properties`, the members
    /// of the record `record_name` of an impl for `self_ty`, does not give.
    pub(super) fn read_defaults(
        &self,
        counting: Counting,
        self_ty: &Type,
        record_name: &str,
        properties: &mut Vec<(String, JsExpression<'a>)>,
    ) {
        let defaults: &[ReadDefault] = match counting {
            Counting::Read => {
                properties.push(self.read_buf_default(self_ty, record_name));
                &READ
            }
            Counting::BufRead => &BUF_READ,
            Counting::Seek => &SEEK,
            // `io::Write`'s are `write_defaults`'.
            Counting::Write => return,
        };
        let holding = self.program.integers;
        let reader = "reader";
        for (method, function, operands, given) in defaults {
            let method = method.as_str();
            if properties.iter().any(|(name, _)| name == method) {
                continue;
            }
            let params = std::iter::once(JsParam {
                name: reader.to_string(),
                ty: Some(self.mutable_target(self_ty)),
                optional: false,
            })
            .chain(operands.iter().map(|operand| JsParam {
                name: operand.name().to_string(),
                ty: Some(self.compile_type(&operand.ty())),
                optional: false,
            }))
            .collect();
            // An offset a program that holds `i64` as a number gives is the runtime's bigint.
            let operand = |operand: &Operand| {
                let value = self.js.ident(operand.name());
                match operand {
                    Operand::Offset if holding == IntegerHolding::Number => self.js.call(
                        self.runtime_member(
                            RuntimeValue::IntegerCrossing,
                            CrossingMethod::BigI64.as_str(),
                        ),
                        [value],
                    ),
                    Operand::Offset
                    | Operand::Bytes
                    | Operand::ByteVec
                    | Operand::Text
                    | Operand::Byte
                    | Operand::Buffers => value,
                }
            };
            let record = match counting {
                Counting::Read => self.js.ident(record_name),
                Counting::BufRead | Counting::Seek | Counting::Write => {
                    self.exact_record(counting, self.js.ident(record_name))
                }
            };
            let call = self.js.call(
                self.runtime_member(RuntimeValue::Io, function),
                [record, self.js.ident(reader)]
                    .into_iter()
                    .chain(operands.iter().map(operand)),
            );
            let held = match (given, holding) {
                (Given::Count, IntegerHolding::Bigint) => Some("wideCount"),
                (Given::Count, IntegerHolding::Number) => Some("numberCount"),
                (Given::Position, IntegerHolding::Number) => Some("heldPosition"),
                (Given::Count, IntegerHolding::Exact)
                | (Given::Position, IntegerHolding::Exact | IntegerHolding::Bigint)
                | (
                    Given::Nothing | Given::Held,
                    IntegerHolding::Exact | IntegerHolding::Bigint | IntegerHolding::Number,
                ) => None,
            };
            let call = match held {
                Some(held) => self
                    .js
                    .call(self.runtime_member(RuntimeValue::Io, held), [call]),
                None => call,
            };
            properties.push((
                method.to_string(),
                self.js.typed_arrow_expr(
                    &[],
                    params,
                    Some(self.compile_type(&given.output())),
                    call,
                ),
            ));
        }
        // Rust's default says a reader reads into no run of buffers at once.
        let vectored = TraitMethod::IsReadVectored.as_str();
        if counting == Counting::Read && !properties.iter().any(|(name, _)| name == vectored) {
            let params = vec![JsParam {
                name: reader.to_string(),
                ty: Some(self.compile_type(self_ty)),
                optional: false,
            }];
            properties.push((
                vectored.to_string(),
                self.js.typed_arrow_expr(
                    &[],
                    params,
                    Some(self.js.ty_boolean()),
                    self.js.bool(false),
                ),
            ));
        }
    }

    /// `read_buf` of the record `record_name` of an impl for `self_ty`: Rust's default, which
    /// counts as the impl's `read` does, since only the runtime calls it, through the record
    /// counted as it counts.
    fn read_buf_default(&self, self_ty: &Type, record_name: &str) -> (String, JsExpression<'a>) {
        let reader = "reader";
        let buf = Operand::Bytes;
        let cursor = "cursor";
        let params = vec![
            JsParam {
                name: reader.to_string(),
                ty: Some(self.mutable_target(self_ty)),
                optional: false,
            },
            JsParam {
                name: buf.name().to_string(),
                ty: Some(self.compile_type(&buf.ty())),
                optional: false,
            },
            JsParam {
                name: cursor.to_string(),
                ty: Some(self.runtime_type(RuntimeType::ReadCursor)),
                optional: false,
            },
        ];
        let call = self.js.call(
            self.runtime_member(RuntimeValue::Io, "defaultReadBuf"),
            [
                self.js.ident(record_name),
                self.js.ident(reader),
                self.js.ident(buf.name()),
                self.js.ident(cursor),
            ],
        );
        (
            TraitMethod::ReadBuf.as_str().to_string(),
            self.js.typed_arrow_expr(
                &[],
                params,
                Some(self.compile_type(&Given::Held.output())),
                call,
            ),
        )
    }
}
