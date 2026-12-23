//! The witnesses of the standard library's impls for a reference: what it refers to, compared
//! through the impl of the reference, and Swift's own copy of a shared one.

use rydshift_ir::call::Proof;
use rydshift_ir::generics::GenericArgument;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;
use crate::types;

impl SwiftCodegen<'_> {
    /// Whether Swift holds the reference `ty` as where what it refers to lies.
    fn held_as_place(&self, ty: &Type) -> bool {
        match ty {
            Type::Reference {
                mutable: true,
                pointee,
            } => !types::mutable_reference_is_object(pointee),
            _ => self.written_as_place(ty),
        }
    }

    /// How the reference `ty` is held where it is compared.
    fn referring(&self, ty: &Type, span: SpanId) -> Option<SwiftType> {
        let Type::Reference { pointee, .. } = ty else {
            return self
                .swift_type(ty, Some(span))
                .map(|whole| runtime_type(Runtime::HeldWhole, vec![whole]));
        };
        Some(match &**pointee {
            Type::Slice(element) if self.held_as_place(ty) => runtime_type(
                Runtime::HeldSlice,
                vec![self.swift_type(element, Some(span))?],
            ),
            _ if self.held_as_place(ty) => runtime_type(
                Runtime::HeldPlace,
                vec![self.swift_type(pointee, Some(span))?],
            ),
            _ => runtime_type(
                Runtime::HeldWhole,
                vec![self.swift_type(pointee, Some(span))?],
            ),
        })
    }

    /// The witness of `witnessed` of the reference `ty`.
    pub(super) fn reference_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let Type::Reference { mutable, pointee } = ty else {
            self.error(
                span,
                "rydshift: the witness of a reference of what is no reference",
            );
            return None;
        };
        let name = witnessed.name();
        let absent = || {
            self.error(
                span,
                "rydshift: rustc selected a standard witness for a trait the type does not implement",
            );
            None
        };
        Some(match witnessed {
            // A reference is formatted and compared as what it refers to, by the impl its
            // own holds for that.
            Witnessed::Format(_)
            | Witnessed::PartialEq
            | Witnessed::PartialOrd
            | Witnessed::Ord
            | Witnessed::Hash => {
                let referred = proof
                    .nested
                    .first()
                    .filter(|inner| inner.trait_ref.self_ty == **pointee);
                let inner = match referred {
                    Some(referred) => self.witness_type(referred, span)?,
                    None => self.standard_witness(witnessed, pointee, proof, span)?,
                };
                // A reference Swift holds as what it refers to compares it by the impl of
                // its own, which hands what it refers to the line that calls it; a `&mut`
                // of a value that is not changed in place, and a shared reference that keeps
                // where its place lies, is a `MutRef` of it.
                let held = !*mutable && self.written_as_place(ty);
                if matches!(
                    witnessed,
                    Witnessed::PartialEq | Witnessed::PartialOrd | Witnessed::Ord
                ) {
                    let other = match proof.trait_ref.arguments.first() {
                        Some(GenericArgument::Type(other)) => other,
                        Some(GenericArgument::Const(_)) | None => ty,
                    };
                    if self.held_as_place(ty) || self.held_as_place(other) {
                        let sites = if *mutable {
                            Runtime::MutableReference
                        } else {
                            Runtime::SharedReference
                        };
                        return Some(
                            runtime_type(
                                Runtime::Compared,
                                vec![
                                    self.referring(ty, span)?,
                                    self.referring(other, span)?,
                                    runtime_type(sites, Vec::new()),
                                ],
                            )
                            .member(name, vec![inner]),
                        );
                    }
                }
                // A slice held as where its elements lie is hashed as those.
                if let Type::Slice(element) = &**pointee
                    && witnessed == Witnessed::Hash
                    && self.held_as_place(ty)
                {
                    return Some(
                        runtime_type(
                            Runtime::HeldSlice,
                            vec![self.swift_type(element, Some(span))?],
                        )
                        .member(name, vec![inner]),
                    );
                }
                if (!*mutable && !held) || types::mutable_reference_is_object(pointee) {
                    let sites = if *mutable {
                        Runtime::MutableReference
                    } else {
                        Runtime::SharedReference
                    };
                    return Some(match witnessed {
                        Witnessed::PartialEq | Witnessed::PartialOrd | Witnessed::Ord => {
                            runtime_type(
                                Runtime::Referred,
                                vec![
                                    self.swift_type(pointee, Some(span))?,
                                    runtime_type(sites, Vec::new()),
                                ],
                            )
                            .member(name, vec![inner])
                        }
                        Witnessed::Format(FmtTrait::Display) if !to_string_specialized(ty) => {
                            runtime_type(Runtime::Unspecialized, vec![inner])
                        }
                        Witnessed::Format(_)
                        | Witnessed::Hash
                        | Witnessed::Clone
                        | Witnessed::Copy
                        | Witnessed::Hasher => inner,
                    });
                }
                // A mutable slice is formatted as the elements it views.
                if let Type::Slice(element) = &**pointee
                    && witnessed == Witnessed::Format(FmtTrait::Debug)
                {
                    return Some(
                        runtime_type(
                            Runtime::MutSlice,
                            vec![self.swift_type(element, Some(span))?],
                        )
                        .member(name, vec![inner]),
                    );
                }
                match witnessed {
                    Witnessed::Format(FmtTrait::Display) if held && !to_string_specialized(ty) => {
                        runtime_type(
                            Runtime::Unspecialized,
                            vec![
                                runtime_type(
                                    Runtime::MutRef,
                                    vec![self.swift_type(pointee, Some(span))?],
                                )
                                .member(name, vec![inner]),
                            ],
                        )
                    }
                    Witnessed::Format(_) | Witnessed::Hash => {
                        runtime_type(Runtime::MutRef, vec![self.swift_type(pointee, Some(span))?])
                            .member(name, vec![inner])
                    }
                    // Compared above, each held as the place it is.
                    Witnessed::PartialEq
                    | Witnessed::PartialOrd
                    | Witnessed::Ord
                    | Witnessed::Clone
                    | Witnessed::Copy
                    | Witnessed::Hasher => return absent(),
                }
            }
            // A shared reference is copied by Swift's copy of it.
            Witnessed::Clone | Witnessed::Copy => {
                runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
            }
            // `impl Hasher for &mut H` asks the hasher it borrows.
            Witnessed::Hasher if *mutable => {
                runtime_type(Runtime::MutRef, vec![self.swift_type(pointee, Some(span))?]).member(
                    name,
                    vec![{
                        let Some(hasher) = proof.nested.first() else {
                            self.error(
                                span,
                                "rydshift: an impl of a generic type without its parameter's",
                            );
                            return None;
                        };
                        self.witness_type(hasher, span)?
                    }],
                )
            }
            Witnessed::Hasher => return absent(),
        })
    }
}

/// Whether the standard library's `to_string` specializes for the reference `ty`, as it does
/// for `&str` through as many as twelve shared references: of any other, the referred value's
/// witness writes it, but its `to_string` is the unspecialized one.
fn to_string_specialized(ty: &Type) -> bool {
    let mut depth = 0_usize;
    let mut current = ty;
    while let Type::Reference {
        mutable: false,
        pointee,
    } = current
    {
        depth = depth.saturating_add(1);
        current = pointee;
    }
    *current == Type::Str && depth <= 12
}
