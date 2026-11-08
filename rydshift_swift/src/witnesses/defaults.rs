//! The witnesses of the standard library's `Default`.

use rydshift_ir::TableGroup;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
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
            // A `Wrapping` or a `Saturating` is its integer, whose default is its own.
            Type::Std(StdType::Wrapping | StdType::Saturating, held)
                if let Some(integer) = held.first() =>
            {
                return self.default_witness(integer, proof, span);
            }
            Type::Float(float) => Runtime::Floating
                .ty(vec![types::float(*float)])
                .member("Default", Vec::new()),
            Type::Bool => named(Runtime::Boolean),
            Type::Char => named(Runtime::Char),
            Type::Unit => named(Runtime::Unit),
            // `&str` and `&[T]` are empty.
            Type::Reference {
                mutable: false,
                pointee,
            } if matches!(**pointee, Type::Str) => named(Runtime::Str),
            Type::Reference {
                mutable: false,
                pointee,
            } if let Type::Slice(element) = &**pointee => Runtime::Slices
                .ty(vec![self.swift_type(element, Some(span))?])
                .member("Default", Vec::new()),
            Type::Reference {
                mutable: true,
                pointee,
            } if let Type::Slice(element) = &**pointee => Runtime::MutSlice
                .ty(vec![self.swift_type(element, Some(span))?])
                .member("Default", Vec::new()),
            Type::Std(StdType::String, _) => named(Runtime::RustString),
            Type::Std(StdType::Duration, _) => named(Runtime::RustDuration),
            Type::Std(StdType::FmtError, _) => named(Runtime::FmtError),
            Type::Std(StdType::DefaultHasher, _) => named(Runtime::DefaultHasher),
            Type::Std(StdType::RandomState, _) => named(Runtime::RandomState),
            Type::Std(StdType::BTreeMap | StdType::BTreeSet, arguments) => {
                return self.tree_default_witness(ty, arguments, proof, span);
            }
            Type::Std(StdType::HashMap, arguments) => {
                return self.hashed_default_witness(ty, arguments, 2, proof, span);
            }
            Type::Std(StdType::HashSet, arguments) => {
                return self.hashed_default_witness(ty, arguments, 1, proof, span);
            }
            // Swift holds an option as an optional, whose impls are the runtime's `Option`'s.
            Type::Std(StdType::Option, arguments) => Runtime::Option
                .ty(arguments
                    .iter()
                    .take(1)
                    .map(|payload| self.swift_type(payload, Some(span)))
                    .collect::<Option<_>>()?)
                .member("Default", Vec::new()),
            // An empty vector or deque, made with the layout it grows by.
            Type::Std(StdType::Vec | StdType::VecDeque, _) => self
                .swift_type(ty, Some(span))?
                .member("Default", vec![self.table_items_kind(proof, span)?]),
            Type::Std(
                StdType::BuildHasherDefault | StdType::PhantomData | StdType::RangeFull,
                _,
            ) => self
                .swift_type(ty, Some(span))?
                .member("Default", Vec::new()),
            // Each is made of its parameter's default: what a pointer, a cell, a lock or a
            // `Reverse` holds, and both ends of a range.
            Type::Std(
                StdType::Box
                | StdType::Reverse
                | StdType::AssertUnwindSafe
                | StdType::Rc
                | StdType::Cell
                | StdType::RefCell
                | StdType::Mutex
                | StdType::RwLock
                | StdType::Range,
                _,
            ) => {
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
            // An owned value of the owned type's default, by the `ToOwned` of what it borrows.
            Type::Std(StdType::Cow, _) => {
                let bound = |by: StdTrait| {
                    proof
                        .nested
                        .iter()
                        .find(|nested| nested.trait_ref.trait_id == TraitId::Std(by))
                };
                let (Some(owning), Some(made)) =
                    (bound(StdTrait::ToOwned), bound(StdTrait::Default))
                else {
                    self.error(
                        span,
                        "rydshift: an impl of a generic type without its parameter's",
                    );
                    return None;
                };
                let witnesses = vec![
                    self.owned_witness(owning, span)?,
                    self.witness_type(made, span)?,
                ];
                self.swift_type(ty, Some(span))?
                    .member("Default", witnesses)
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
            Type::Tuple(fields) if fields.len() == 1 => {
                let Some(inner) = proof.nested.first() else {
                    self.error(
                        span,
                        "rydshift: an impl of a generic type without its parameter's",
                    );
                    return None;
                };
                let witness = self.witness_type(inner, span)?;
                self.swift_type(ty, Some(span))?
                    .member("Default", vec![witness])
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

    /// The witness of `Default` for `ty`, a hash map or set whose state is its parameter at
    /// `state_at`: an empty one of the state's default, made with how its keys hash and compare,
    /// what makes its hashers, and the group and the size of entries its table grows by.
    fn hashed_default_witness(
        &self,
        ty: &Type,
        arguments: &[Type],
        state_at: usize,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let (Some(key), Some(state)) = (arguments.first(), arguments.get(state_at)) else {
            self.error(span, "rydshift: a collection without its parameters");
            return None;
        };
        let mut witnesses = Vec::new();
        for (trait_id, part) in [
            (StdTrait::Default, state),
            (StdTrait::Hash, key),
            (StdTrait::PartialEq, key),
            (StdTrait::BuildHasher, state),
        ] {
            witnesses.push(self.nested_witness(proof, trait_id, part, span)?);
        }
        witnesses.push(self.table_group_kind());
        witnesses.push(self.table_items_kind(proof, span)?);
        Some(
            self.swift_type(ty, Some(span))?
                .member("Default", witnesses),
        )
    }

    /// The runtime's type of the group of control bytes the target's tables read.
    pub(super) fn table_group_kind(&self) -> SwiftType {
        let kind = match self.context.krate.table_group {
            TableGroup::Wide => "Wide",
            TableGroup::Neon => "Neon",
            TableGroup::Generic => "Generic",
            TableGroup::GenericNarrow => "GenericNarrow",
        };
        runtime_type(Runtime::TableGroup, Vec::new()).member(kind, Vec::new())
    }

    /// The runtime's type of the layout of what the collection `proof` makes holds: a table's
    /// entries, whose size decides how many buckets a small one starts with, as hashbrown's
    /// `capacity_to_buckets` reads it, or a vector's elements, which it grows by.
    pub(crate) fn table_items_kind(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let missing = "rydshift: a collection made without the layout it grows by";
        let Some(site) = proof.layouts else {
            self.error(span, missing);
            return None;
        };
        let Some(handed) = self
            .context
            .krate
            .layouts_of(site.krate)
            .and_then(|layouts| layouts.site(site.index))
        else {
            self.error(span, "rydshift: a site of layouts its crate does not have");
            return None;
        };
        match handed.first() {
            Some(entry) => self.growth_kind(entry, span),
            None => {
                self.error(span, missing);
                None
            }
        }
    }
}
