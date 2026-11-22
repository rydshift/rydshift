//! A bound by `AtomicPrimitive` hands no witness: Rust's atomic of a type parameter has no method,
//! so generic code only holds one, the runtime's `RustAtomic`, which Swift makes only of a
//! `RustAtomicValue`. The bound is that requirement of Swift's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::{Concurrency, Runtime};
use crate::swift::{Relation, Requirement};

impl SwiftCodegen<'_> {
    /// What a `where` clause requires for `bound` where it is a bound by `AtomicPrimitive` on a
    /// type parameter or a projection: that the type is a value the runtime's atomic holds. A
    /// bound on any other type is proved where it is written.
    pub(crate) fn atomic_requirements(
        &self,
        bound: &TraitRef,
        span: SpanId,
    ) -> Option<Vec<Requirement>> {
        if bound.trait_id != TraitId::Std(StdTrait::AtomicPrimitive)
            || !matches!(bound.self_ty, Type::Parameter(_) | Type::Projection { .. })
        {
            return Some(Vec::new());
        }
        Some(vec![Requirement {
            left: self.swift_type(&bound.self_ty, Some(span))?,
            relation: Relation::Conforms,
            right: Runtime::Concurrency(Concurrency::RustAtomicValue).ty(Vec::new()),
        }])
    }
}
