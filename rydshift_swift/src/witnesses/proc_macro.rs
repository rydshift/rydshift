//! The witnesses of `proc_macro`'s impls that are no plain value's: the empty stream's, the error
//! of expanding it, the `FromStr` that asks the bridge to lex, and `LexError`'s `Error`, which no
//! value has. `Delimiter`, `Spacing` and the types of which no value exists are plain values
//! (`standard/plain/kinds.rs`).

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::proc_macro::{ProcMacroType, StreamCollection, StreamExtension};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// The name of the witness `names` pairs with `trait_id`.
fn named(trait_id: StdTrait, names: &[(StdTrait, &'static str)]) -> Option<&'static str> {
    names
        .iter()
        .find_map(|(named, name)| (*named == trait_id).then_some(*name))
}

fn never() -> SwiftType {
    SwiftType::named("Swift", &["Never"])
}

impl SwiftCodegen<'_> {
    /// The witness of `proof`, a standard impl, where it is one of `proc_macro`'s that is no plain
    /// value's; `None` for any other.
    pub(super) fn proc_macro_witness(&self, proof: &Proof) -> Option<SwiftType> {
        let TraitId::Std(trait_id) = proof.trait_ref.trait_id else {
            return None;
        };
        let own = proof.trait_ref.self_ty.peel_shared_references();
        let Type::Std(StdType::ProcMacro(held), _) = own else {
            return None;
        };
        let member = |runtime: Runtime, name: &str| {
            Some(runtime_type(runtime, Vec::new()).member(name, Vec::new()))
        };
        let item = proof.trait_ref.types().next();
        match held {
            ProcMacroType::TokenStream => {
                let name = match trait_id {
                    StdTrait::FromIterator => match StreamCollection::of(own, item?)? {
                        StreamCollection::Trees => "FromTrees",
                        StreamCollection::Streams => "FromStreams",
                    },
                    StdTrait::Extend => match StreamExtension::of(own, item?)? {
                        StreamExtension::Trees => "ExtendTrees",
                        StreamExtension::Streams => "ExtendStreams",
                        StreamExtension::Items => "ExtendItems",
                    },
                    other => named(
                        other,
                        &[
                            (StdTrait::Fmt(FmtTrait::Debug), "Debug"),
                            (StdTrait::Fmt(FmtTrait::Display), "Display"),
                            (StdTrait::Clone, "Clone"),
                            (StdTrait::Default, "Default"),
                            (StdTrait::FromStr, "FromStr"),
                            (StdTrait::IntoIterator, "IntoIterator"),
                        ],
                    )?,
                };
                member(Runtime::TokenStream, name)
            }
            ProcMacroType::ExpandError => {
                let name = named(
                    trait_id,
                    &[
                        (StdTrait::Fmt(FmtTrait::Debug), "Debug"),
                        (StdTrait::Fmt(FmtTrait::Display), "Display"),
                        (StdTrait::Error, "Error"),
                    ],
                )?;
                member(Runtime::ExpandError, name)
            }
            // The trees of a stream, of which there are none, stepped as the runtime's iterator.
            ProcMacroType::TokenStreamIntoIter => (trait_id == StdTrait::Iterator).then(|| {
                runtime_type(
                    Runtime::IteratingAs,
                    vec![never(), runtime_type(Runtime::Iter, vec![never()])],
                )
            }),
            ProcMacroType::Literal => (trait_id == StdTrait::FromStr).then(|| {
                runtime_type(Runtime::ProcMacro, Vec::new()).member("FromStr", vec![never()])
            }),
            ProcMacroType::LexError => {
                (trait_id == StdTrait::Error).then(|| never().member("Error", Vec::new()))
            }
            ProcMacroType::Delimiter
            | ProcMacroType::Spacing
            | ProcMacroType::Span
            | ProcMacroType::Group
            | ProcMacroType::Punct
            | ProcMacroType::Ident
            | ProcMacroType::TokenTree => None,
        }
    }
}
