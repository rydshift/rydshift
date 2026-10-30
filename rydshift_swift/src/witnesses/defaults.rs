//! The witnesses of the standard library's `Default`.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types;

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `Default` of `ty`, whose nested proofs `proof`
    /// holds.
    pub(super) fn default_witness(
        &self,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let named =
            |runtime: Runtime| runtime_type(runtime, Vec::new()).member("Default", Vec::new());
        Some(match ty {
            Type::Int(int) => Runtime::Integer
                .ty(vec![types::integer(*int)])
                .member("Default", Vec::new()),
            Type::Float(float) => Runtime::Floating
                .ty(vec![types::float(*float)])
                .member("Default", Vec::new()),
            Type::Bool => named(Runtime::Boolean),
            Type::Char => named(Runtime::Char),
            Type::Unit => named(Runtime::Unit),
            Type::Std(StdType::String, _) => named(Runtime::RustString),
            Type::Std(StdType::Duration, _) => named(Runtime::RustDuration),
            Type::Std(StdType::FmtError, _) => named(Runtime::FmtError),
            Type::Std(StdType::DefaultHasher, _) => named(Runtime::DefaultHasher),
            Type::Std(StdType::RandomState, _) => named(Runtime::RandomState),
            Type::Std(StdType::BTreeMap | StdType::BTreeSet, arguments) => {
                return self.tree_default_witness(ty, arguments, proof, span);
            }
            Type::Std(
                StdType::Vec | StdType::Option | StdType::BuildHasherDefault | StdType::VecDeque,
                _,
            ) => self
                .swift_type(ty, Some(span))?
                .member("Default", Vec::new()),
            Type::Std(StdType::Box | StdType::Rc | StdType::Cell | StdType::RefCell, _) => {
                let Some(held) = proof.nested.first() else {
                    self.error(
                        span,
                        "rydshift: an impl of a generic type without its parameter's",
                    );
                    return None;
                };
                let held = self.witness_type(held, span)?;
                self.swift_type(ty, Some(span))?
                    .member("Default", vec![held])
            }
            Type::Tuple(fields) if fields.len() > 1 => {
                let mut witnesses = Vec::new();
                for index in 0..fields.len() {
                    let Some(inner) = proof.nested.get(index) else {
                        self.error(
                            span,
                            "rydshift: an impl of a generic type without its parameter's",
                        );
                        return None;
                    };
                    witnesses.push(self.witness_type(inner, span)?);
                }
                runtime_type(Runtime::TupleDefault, witnesses)
            }
            Type::Never
            | Type::Str
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                return self
                    .unsupported(Some(span), "the standard library's `Default` of this type");
            }
        })
    }
}
