//! The runtime witnesses a text `Cow`'s and `str`'s equality and a sequence's traits are named by.

use super::super::Witnessed;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

/// The runtime's witness of `PartialEq` between a `Cow` of `str` and text of another type, `str`
/// or a `String`, either side first, where `proof` is one.
pub(super) fn cow_text_equality(proof: &Proof) -> Option<&'static str> {
    let own = proof.trait_ref.self_ty.peel_references();
    let other = proof.trait_ref.types().next()?.peel_references();
    let text_cow = |ty: &Type| matches!(ty, Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str));
    let string = |ty: &Type| matches!(ty, Type::Std(StdType::String, _));
    if text_cow(own) && *other == Type::Str {
        Some("EqStr")
    } else if text_cow(own) && string(other) {
        Some("EqString")
    } else if *own == Type::Str && text_cow(other) {
        Some("StrEq")
    } else if string(own) && text_cow(other) {
        Some("StringEq")
    } else {
        None
    }
}

/// Whether `proof` is `PartialEq<String>` of `str` or of a reference to it, an impl of its own
/// rather than the one of references, which the runtime's `RustString.StrEq` witnesses.
pub(super) fn str_string_equality(proof: &Proof) -> bool {
    proof.trait_ref.self_ty.peel_references() == &Type::Str
        && proof
            .trait_ref
            .types()
            .next()
            .is_some_and(|other| matches!(other, Type::Std(StdType::String, _)))
}

/// The name of the witness of `witnessed` of a sequence: one of `PartialEq` by the shape of what
/// it is compared with, which is a vector, an array or a slice of the same shape otherwise.
pub(super) fn sequence_witness(witnessed: Witnessed, proof: &Proof) -> &'static str {
    if witnessed != Witnessed::PartialEq {
        return witnessed.name();
    }
    let compared = proof.trait_ref.types().next().map(Type::peel_references);
    let own = proof.trait_ref.self_ty.peel_references();
    match compared {
        Some(Type::Array { .. }) if !matches!(own, Type::Array { .. }) => "PartialEqArray",
        Some(Type::Slice(_)) if !matches!(own, Type::Slice(_)) => "PartialEqSlice",
        Some(Type::Std(StdType::Vec, _)) if !matches!(own, Type::Std(StdType::Vec, _)) => {
            "PartialEqVec"
        }
        Some(_) | None => "PartialEq",
    }
}
