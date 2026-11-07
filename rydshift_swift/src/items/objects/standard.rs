//! A trait object of a trait of the standard library's is the runtime's: `DynDebug` writes the
//! value it was made of, `DynDisplay` writes it, `DynError` writes it both ways and gives its
//! source, `DynHasher` writes through it, `DynAny` tells it apart by its type (`any.rs`), and
//! `DynAuto`, an object of auto traits alone, only holds it. Each but `DynDebug` drops the value
//! where it owns it.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::made::{Made, Pointer, shared_receiver};
use super::shape::Formatted;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;

/// A trait of the standard library's whose trait object is the runtime's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Standard {
    Debug,
    Display,
    Error,
    Hasher,
    Any,
    /// An object of auto traits alone, which Rust names by the first of them.
    Auto,
}

impl Standard {
    pub(super) fn of(trait_id: StdTrait) -> Option<Standard> {
        if trait_id == StdTrait::Fmt(FmtTrait::Debug) {
            Some(Standard::Debug)
        } else if trait_id == StdTrait::Fmt(FmtTrait::Display) {
            Some(Standard::Display)
        } else if trait_id == StdTrait::Error {
            Some(Standard::Error)
        } else if trait_id == StdTrait::Hasher {
            Some(Standard::Hasher)
        } else if trait_id == StdTrait::Any {
            Some(Standard::Any)
        } else if trait_id.is_marker() {
            Some(Standard::Auto)
        } else {
            None
        }
    }

    /// The runtime's type of the object.
    pub(super) fn runtime(self) -> Runtime {
        match self {
            Standard::Debug => Runtime::DynDebug,
            Standard::Display => Runtime::DynDisplay,
            Standard::Error => Runtime::DynError,
            Standard::Hasher => Runtime::DynHasher,
            Standard::Any => Runtime::DynAny,
            Standard::Auto => Runtime::DynAuto,
        }
    }

    /// Whether the object drops the value it was made of where it owns it: `DynDebug` holds no
    /// glue.
    fn drops(self) -> bool {
        match self {
            Standard::Debug => false,
            Standard::Display
            | Standard::Error
            | Standard::Hasher
            | Standard::Any
            | Standard::Auto => true,
        }
    }

    /// Whether the object calls a method of the value it was made of, or reads it.
    fn reads(self) -> bool {
        match self {
            Standard::Debug
            | Standard::Display
            | Standard::Error
            | Standard::Hasher
            | Standard::Any => true,
            Standard::Auto => false,
        }
    }

    /// The traits of `std::fmt` whose witness the object has, in the order it is made with their
    /// `fmt`.
    pub(super) fn formats(self) -> &'static [Formatted] {
        match self {
            Standard::Debug => &[Formatted::Debug],
            Standard::Display => &[Formatted::Display],
            Standard::Error => &[Formatted::Display, Formatted::Debug],
            Standard::Hasher | Standard::Any | Standard::Auto => &[],
        }
    }
}

/// The trait a trait object is of, which decides what it is made as.
#[derive(Clone, Copy)]
pub(super) enum Principal {
    /// A trait of the crate's, whose object is the struct beside its protocol.
    User(SymbolId),
    Standard(Standard),
}

impl Principal {
    pub(super) fn of(trait_id: TraitId) -> Option<Principal> {
        match trait_id {
            TraitId::User(symbol) => Some(Principal::User(symbol)),
            TraitId::Std(std_trait) => Standard::of(std_trait).map(Principal::Standard),
        }
    }

    /// Whether the object drops the value it was made of where it owns it.
    pub(super) fn drops(self) -> bool {
        match self {
            Principal::User(_) => true,
            Principal::Standard(standard) => standard.drops(),
        }
    }

    /// Whether the object calls a method of the value it was made of, or reads it.
    pub(super) fn reads(self, module: &SwiftCodegen<'_>) -> bool {
        match self {
            Principal::User(symbol) => module.object_reads(symbol),
            Principal::Standard(standard) => standard.reads(),
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The object of `principal` made over `made`, whose impl `proof` selects, which fixes the
    /// trait's associated types at `fixed`.
    pub(super) fn made_object(
        &mut self,
        principal: Principal,
        proof: &Proof,
        made: &Made<'_>,
        fixed: &[(AssociatedTypeId, Type)],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match principal {
            Principal::User(symbol) => self.object_value(symbol, proof, made, fixed, span),
            Principal::Standard(standard) => self.standard_value(standard, proof, made, span),
        }
    }

    /// The runtime's object of `standard` made over `made`: the `fmt` of each trait of
    /// `std::fmt` it has, by `proof`'s impl or the impl of a supertrait it stands on, an error's
    /// source, and the glue where it holds one.
    fn standard_value(
        &mut self,
        standard: Standard,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if standard == Standard::Any {
            return self.any_value(proof, made, span);
        }
        if standard == Standard::Hasher {
            return self.hasher_value(proof, made, span);
        }
        let mut parts = Vec::new();
        for formatted in standard.formats() {
            if proof.trait_ref.trait_id == formatted.trait_id() {
                let witness = self.module.witness_type(proof, span)?;
                parts.push(self.format_closure(witness, shared_receiver(made)));
            } else {
                parts.push(self.object_format(*formatted, proof, made, span)?);
            }
        }
        if standard == Standard::Error {
            parts.push(self.source_closure(proof, made, span)?);
        }
        if standard.drops() {
            parts.push(made.glue.clone());
        }
        Some(standard.runtime().value().call(parts))
    }

    /// A `dyn Hasher` over the mutable place it was made from, dispatching every method through
    /// the concrete hasher's witness so its overrides and Rust's defaults are preserved.
    fn hasher_value(
        &mut self,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let witness = self.module.witness_type(proof, span)?;
        let hasher = Runtime::DynHasher.value();
        let made_hasher = match made.pointer {
            Pointer::Mutable => hasher,
            Pointer::Shared => hasher.member("shared"),
            Pointer::Boxed => hasher.member("boxed"),
        };
        Some(made_hasher.call(vec![
            made.held.clone(),
            SwiftExpression::Metatype(witness),
            made.glue.clone(),
        ]))
    }
}
