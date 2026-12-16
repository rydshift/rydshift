//! A call of a function of `std::fs`, a method of one of its types, or one of `Path`'s that asks
//! the file system: a static of the runtime's `Fs`, handed the bytes of each path and the
//! contents it views by `AsRef`. What it takes by value to view drops as it returns.

use rydshift_ir::call::{Call, Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::fs::{FsFunction, Viewed};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::library::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::{FsName, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement};

/// Whether `proof` is of `AsRef` of what `viewed` names, for `ty`.
fn views(proof: &Proof, ty: &Type, viewed: Viewed) -> bool {
    proof.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
        && proof.trait_ref.self_ty == *ty
        && match (viewed, proof.trait_ref.types().next()) {
            (Viewed::Path, Some(Type::Std(StdType::Path(PathType::Path), _))) => true,
            (Viewed::Bytes, Some(Type::Slice(element))) => **element == Type::Int(IntType::U8),
            (Viewed::Path | Viewed::Bytes, _) => false,
        }
}

/// Whether the runtime's function may panic: those that grow a vector or a path, or make a
/// buffered writer, which may each meet a capacity overflow.
const fn may_panic(function: FsFunction) -> bool {
    matches!(
        function,
        FsFunction::Read
            | FsFunction::ReadToString
            | FsFunction::Write
            | FsFunction::Copy
            | FsFunction::DirEntryPath
            | FsFunction::Absolute
            | FsFunction::FileCreateBuffered
    )
}

impl<'ir> Lowering<'ir, '_> {
    pub(super) fn fs_call(
        &mut self,
        function: FsFunction,
        call: &'ir Call,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let mut values = self.operands(arguments.iter(), out)?;
        // What each operand is viewed as, the receiver of a method that views one viewed as
        // itself.
        let first = usize::from(function.views_after_receiver());
        let viewed: &[Viewed] = if function.views_after_receiver() {
            &[Viewed::Path]
        } else {
            function.viewed()
        };
        let mut dropped = Vec::new();
        for ((argument, value), viewed) in arguments
            .iter()
            .zip(values.iter_mut())
            .skip(first)
            .zip(viewed.iter().copied())
        {
            let Some(proof) = call
                .proofs
                .iter()
                .find(|proof| views(proof, &argument.ty, viewed))
            else {
                self.module.error(
                    span,
                    "rydshift: a file system function without the `AsRef` it views its operand by",
                );
                return None;
            };
            let held = if self.module.has_glue(&argument.ty, span)? {
                let held = self.spill(value.clone(), out);
                dropped.extend(self.module.drop_value(&argument.ty, held.clone(), span)?);
                held
            } else {
                value.clone()
            };
            *value = SwiftExpression::TypeName(self.module.witness_type(proof, span)?)
                .member("asRef")
                .call(vec![held])
                .tried();
        }
        let panics = if may_panic(function) {
            Panics::May
        } else {
            Panics::Never
        };
        let made = self.runtime_call_values(
            Called::Made(Runtime::Fs(FsName::Fs), function.runtime_name()),
            panics,
            values,
            span,
        )?;
        self.dropping_after(made, dropped, output, span)
    }
}
