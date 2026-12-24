//! The Swift types of what a call passes: an `inout` pointee, and a function value.

use rydshift_ir::item::{Code, Function};
use rydshift_ir::symbol::{CrateKey, SpanId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;
use crate::swift::Type as SwiftType;

/// Whose types are written: how each holds a shared reference inside what its functions take and
/// give is as that code was generated.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum WrittenFor {
    /// The crate's own code, or that of a crate generated with it.
    Own,
    /// Code that holds every shared reference as the value: an island's.
    Values,
    /// A published translation this crate links.
    Linked(CrateKey),
}

impl SwiftCodegen<'_> {
    /// Whether the shared reference `ty` is the place it was made of in the types being written.
    pub(crate) fn written_as_place(&self, ty: &Type) -> bool {
        self.held_reference(ty)
            && match (self.written_for.get(), ty) {
                (WrittenFor::Own, _) => true,
                (WrittenFor::Linked(krate), Type::Reference { pointee, .. }) => {
                    self.context.addressed.crate_holds(krate, pointee)
                }
                (WrittenFor::Values | WrittenFor::Linked(_), _) => false,
            }
    }

    /// What `write` writes, of types as `whose` code holds them.
    pub(crate) fn written_for<Made>(
        &self,
        whose: WrittenFor,
        write: impl FnOnce() -> Made,
    ) -> Made {
        let outer = self.written_for.replace(whose);
        let made = write();
        self.written_for.set(outer);
        made
    }

    /// Whose code says how what `function` takes and gives is held.
    pub(crate) fn writer_of(&self, function: &Function) -> WrittenFor {
        if matches!(function.code, Code::Island(_)) {
            WrittenFor::Values
        } else if self.context.addressed.alike(function.symbol.krate) {
            WrittenFor::Own
        } else {
            WrittenFor::Linked(function.symbol.krate)
        }
    }

    /// The Swift value a call passes for an `inout` Rust pointee. A slice's mutable view is the
    /// value passed, while every sized pointee is written as the pointee itself.
    pub(crate) fn swift_inout_type(
        &self,
        pointee: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        if let Type::Slice(element) = pointee {
            Some(Runtime::MutSlice.ty(vec![self.swift_type(element, span)?]))
        } else {
            self.swift_type(pointee, span)
        }
    }

    /// Whether a shared reference being written, or given a codec, is the value it refers to: at
    /// the top of an island's signature, which the call converts to and from what the program
    /// holds; anywhere inside it the program's own type is handed as it is.
    pub(crate) fn signature_value(&self) -> bool {
        self.island_signature.get() && self.type_depth.get() <= 1
    }

    /// `write`, one level deeper inside the type being written.
    pub(crate) fn deeper<Made>(&self, write: impl FnOnce() -> Made) -> Made {
        let outer = self.type_depth.get();
        self.type_depth.set(outer.saturating_add(1));
        let made = write();
        self.type_depth.set(outer);
        made
    }

    /// What `write` writes, of types as the binding of the island function `function` holds them
    /// (`items/mod.rs`).
    pub(crate) fn island_written<Made>(
        &self,
        function: &Function,
        write: impl FnOnce() -> Made,
    ) -> Made {
        let outer = self.island_signature.replace(true);
        let outer_places = self
            .island_places
            .replace(self.places_island_references(function));
        let made = self.written_for(WrittenFor::Own, write);
        self.island_signature.set(outer);
        self.island_places.set(outer_places);
        made
    }

    /// `write`, which writes the type of a callable: one an island takes is the program's, called as
    /// the program calls it.
    pub(crate) fn called_by_program<Made>(&self, write: impl FnOnce() -> Made) -> Made {
        let outer = self.island_signature.replace(false);
        let made = self.written_for(WrittenFor::Own, write);
        self.island_signature.set(outer);
        made
    }

    /// The Swift type of a function of `params` giving `output`, which may panic.
    pub(crate) fn function_type(
        &self,
        params: &[Type],
        output: &Type,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        self.called_by_program(|| {
            let swift_params: Option<Vec<SwiftType>> = params
                .iter()
                .map(|param| self.swift_type(param, span))
                .collect();
            Some(SwiftType::Function {
                params: swift_params?,
                throws: Some(Box::new(panic_type())),
                output: Box::new(self.swift_type(output, span)?),
            })
        })
    }
}
