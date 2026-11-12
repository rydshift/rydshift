//! The records of `io::Write`: the runtime's for a vector of bytes, a mutable slice of them and the
//! standard streams, a box's the record of what it holds, and a trait object's each method
//! through its vtable.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::super::TsCodegen;
use super::super::super::decisions::IntegerHolding;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::dynamic::DynField;
use super::super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::super::runtime::{RuntimeType, RuntimeValue};

/// A writer of the standard library whose record the runtime holds.
#[derive(Clone, Copy)]
enum RuntimeWriter {
    Vec,
    VecDeque,
    Slice,
    Stdout,
    Stderr,
}

impl RuntimeWriter {
    fn of(ty: &Type) -> Option<Self> {
        match ty {
            Type::Std(StdType::Vec, arguments)
                if matches!(arguments.as_slice(), [Type::Int(IntType::U8)]) =>
            {
                Some(Self::Vec)
            }
            Type::Std(StdType::VecDeque, arguments)
                if matches!(arguments.as_slice(), [Type::Int(IntType::U8)]) =>
            {
                Some(Self::VecDeque)
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if matches!(&**pointee, Type::Slice(element) if **element == Type::Int(IntType::U8)) => {
                Some(Self::Slice)
            }
            Type::Std(StdType::Stdout | StdType::StdoutLock, _) => Some(Self::Stdout),
            Type::Std(StdType::Stderr | StdType::StderrLock, _) => Some(Self::Stderr),
            // `impl Write for &Stdout` and `&Stderr`: the stream's.
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Std(StdType::Stdout | StdType::Stderr, _)) => {
                Self::of(pointee)
            }
            Type::Reference { .. }
            | Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        }
    }

    const fn record(self) -> &'static str {
        match self {
            Self::Vec => "VecWrite",
            Self::VecDeque => "VecDequeWrite",
            Self::Slice => "SliceWrite",
            Self::Stdout => "StdoutWrite",
            Self::Stderr => "StderrWrite",
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `io::Write` that `bound`, a proof of the standard library's, selects.
    pub(super) fn io_write_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        if let Type::Std(StdType::Box, _) = bound.trait_ref.self_ty
            && let Some(held) = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::IoWrite))
        {
            return self.trait_record(held, span);
        }
        let record = self.runtime_io_write_record(bound, span)?;
        // The runtime counts in numbers, and a program that holds `usize` as a bigint reads its
        // counts so.
        Some(match self.program.integers {
            IntegerHolding::Exact | IntegerHolding::Number => record,
            IntegerHolding::Bigint => self.js.call(
                self.runtime_member(RuntimeValue::Io, "wideWrites"),
                [record],
            ),
        })
    }

    /// The runtime's own record of `io::Write` for the writer `bound`, a proof of the standard
    /// library's, proves it of. It counts in numbers.
    pub(crate) fn runtime_io_write_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        // A box, and a `&mut`, write as what they reach.
        if let Type::Std(StdType::Box, _) | Type::Reference { mutable: true, .. } = &bound.trait_ref.self_ty
            && let Some(held) = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::IoWrite))
        {
            return self.runtime_record(held, span);
        }
        // A buffered writer reaches its writer by the record it was made with.
        if let Type::Std(standard @ (StdType::BufWriter | StdType::LineWriter), _) =
            bound.trait_ref.self_ty.peel_references()
        {
            let namespace = if *standard == StdType::BufWriter {
                RuntimeValue::BufWriter
            } else {
                RuntimeValue::LineWriter
            };
            return Some(self.runtime_member(namespace, "Write"));
        }
        let Some(writer) = RuntimeWriter::of(&bound.trait_ref.self_ty) else {
            self.error(
                span,
                "rydshift: a resolved standard `io::Write` impl has no runtime record",
            );
            return None;
        };
        Some(self.runtime_member(RuntimeValue::Io, writer.record()))
    }

    /// The record of `io::Write` of a trait object: each method the object's own, through the
    /// record its vtable holds by name.
    pub(super) fn io_write_vtable_record(&self, bound: &Proof) -> JsExpression<'a> {
        let js = &self.js;
        let writer = "writer";
        let bytes = Type::Reference {
            mutable: false,
            pointee: Box::new(Type::Slice(Box::new(Type::Int(IntType::U8)))),
        };
        let members = [
            (TraitMethod::Write, Some(self.compile_type(&bytes))),
            (TraitMethod::WriteAll, Some(self.compile_type(&bytes))),
            (
                TraitMethod::WriteFmt,
                Some(self.runtime_type(RuntimeType::Arguments)),
            ),
            (TraitMethod::Flush, None),
        ];
        js.object(members.map(|(method, operand)| {
            let record = js.member(
                js.member(js.ident(writer), DynField::Vtable.as_str()),
                TraitRecordMember::IoWrite.as_str(),
            );
            let mut params = vec![JsParam {
                name: writer.to_string(),
                ty: Some(self.mutable_target(&bound.trait_ref.self_ty)),
                optional: false,
            }];
            let mut values = vec![js.member(js.ident(writer), DynField::Data.as_str())];
            if let Some(operand) = operand {
                params.push(JsParam {
                    name: "operand".to_string(),
                    ty: Some(operand),
                    optional: false,
                });
                values.push(js.ident("operand"));
            }
            (
                method.as_str().to_string(),
                js.arrow_expr(params, js.call(js.member(record, method.as_str()), values)),
            )
        }))
    }
}
