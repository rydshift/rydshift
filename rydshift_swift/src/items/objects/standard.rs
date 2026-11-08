//! A trait object of a trait of the standard library's is the runtime's: `DynDebug` writes the
//! value it was made of, `DynDisplay` writes it, `DynError` writes it both ways and gives its
//! source, `DynHasher` and `DynIoWrite` write through it, `DynAny` tells it apart by its type
//! (`any.rs`), and `DynAuto`, an object of auto traits alone, only holds it. Each drops the value
//! where it owns it.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::TraitObject;

use super::made::{Made, Pointer, shared_receiver, unwritten};
use super::shape::Formatted;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;

/// A trait of the standard library's whose trait object is the runtime's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Standard {
    Format(FmtTrait),
    Error,
    Hasher,
    IoWrite,
    Any,
    /// An object of auto traits alone, which Rust names by the first of them.
    Auto,
}

impl Standard {
    pub(super) fn of(trait_id: StdTrait) -> Option<Standard> {
        if let StdTrait::Fmt(format) = trait_id {
            Some(Standard::Format(format))
        } else if trait_id == StdTrait::Error {
            Some(Standard::Error)
        } else if trait_id == StdTrait::Hasher {
            Some(Standard::Hasher)
        } else if trait_id == StdTrait::IoWrite {
            Some(Standard::IoWrite)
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
            Standard::Format(FmtTrait::Debug) => Runtime::DynDebug,
            Standard::Format(FmtTrait::Display) => Runtime::DynDisplay,
            Standard::Format(FmtTrait::Octal) => Runtime::DynOctal,
            Standard::Format(FmtTrait::LowerHex) => Runtime::DynLowerHex,
            Standard::Format(FmtTrait::UpperHex) => Runtime::DynUpperHex,
            Standard::Format(FmtTrait::Binary) => Runtime::DynBinary,
            Standard::Format(FmtTrait::LowerExp) => Runtime::DynLowerExp,
            Standard::Format(FmtTrait::UpperExp) => Runtime::DynUpperExp,
            Standard::Format(FmtTrait::Pointer) => Runtime::DynPointer,
            Standard::Error => Runtime::DynError,
            Standard::Hasher => Runtime::DynHasher,
            Standard::IoWrite => Runtime::DynIoWrite,
            Standard::Any => Runtime::DynAny,
            Standard::Auto => Runtime::DynAuto,
        }
    }

    /// Whether the object calls a method of the value it was made of, or reads it.
    fn reads(self) -> bool {
        match self {
            Standard::Format(_)
            | Standard::Error
            | Standard::Hasher
            | Standard::IoWrite
            | Standard::Any => true,
            Standard::Auto => false,
        }
    }

    /// The traits of `std::fmt` whose witness the object has, in the order it is made with their
    /// `fmt`.
    pub(super) fn formats(self) -> &'static [Formatted] {
        match self {
            Standard::Format(FmtTrait::Debug) => &[Formatted::Debug],
            Standard::Format(FmtTrait::Display) => &[Formatted::Display],
            Standard::Format(
                FmtTrait::Octal
                | FmtTrait::LowerHex
                | FmtTrait::UpperHex
                | FmtTrait::Binary
                | FmtTrait::LowerExp
                | FmtTrait::UpperExp
                | FmtTrait::Pointer,
            ) => &[],
            Standard::Error => &[Formatted::Display, Formatted::Debug],
            Standard::Hasher | Standard::IoWrite | Standard::Any | Standard::Auto => &[],
        }
    }

    pub(super) fn format_witness(format: FmtTrait) -> &'static str {
        match format {
            FmtTrait::Display => "Display",
            FmtTrait::Debug => "Debug",
            FmtTrait::Octal => "Octal",
            FmtTrait::LowerHex => "LowerHex",
            FmtTrait::UpperHex => "UpperHex",
            FmtTrait::Binary => "Binary",
            FmtTrait::LowerExp => "LowerExp",
            FmtTrait::UpperExp => "UpperExp",
            FmtTrait::Pointer => "Pointer",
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
        object: &TraitObject,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match principal {
            Principal::User(symbol) => self.object_value(symbol, proof, made, object, span),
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
        if let Standard::Format(_) = standard {
            let witness = self.module.witness_type(proof, span)?;
            return Some(standard.runtime().value().call(vec![
                self.format_closure(witness, shared_receiver(made)),
                made.glue.clone(),
            ]));
        }
        if standard == Standard::Any {
            return self.any_value(proof, made, span);
        }
        if standard == Standard::Hasher {
            return self.writer_value(Runtime::DynHasher, proof, made, span);
        }
        if standard == Standard::IoWrite {
            return self.writer_value(Runtime::DynIoWrite, proof, made, span);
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
        parts.push(made.glue.clone());
        Some(standard.runtime().value().call(parts))
    }

    /// A `dyn Hasher` or a `dyn io::Write`, the runtime's `object`, over the mutable place it was
    /// made from, dispatching every method through the concrete writer's witness so its
    /// overrides and Rust's defaults are preserved.
    fn writer_value(
        &mut self,
        object: Runtime,
        proof: &Proof,
        made: &Made<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let witness = self.module.witness_type(proof, span)?;
        let constructor = match made.pointer {
            Pointer::Mutable => object.value(),
            Pointer::Shared => object.value().member("shared"),
            Pointer::Boxed => object.value().member("boxed"),
        };
        let held = if matches!(made.pointer, Pointer::Mutable)
            && crate::types::mutable_reference_is_object(made.concrete)
        {
            unwritten(made.held.clone(), self.ty(made.concrete, span)?)
        } else {
            made.held.clone()
        };
        Some(constructor.call(vec![
            held,
            SwiftExpression::Metatype(witness),
            made.glue.clone(),
        ]))
    }
}
