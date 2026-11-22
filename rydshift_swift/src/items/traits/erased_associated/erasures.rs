//! Which bounds of the standard library's a value generic code holds as `Any` meets through an
//! erased witness of the runtime's (`lang/erased/`): the protocol `Erased<Trait>` beside the
//! trait's `<Trait>Witness`, which forwards each requirement to the impl's witness the enum of the
//! bound finds. Each erasure names the associated types of the protocol beyond `Value` that the
//! enum declares, as the bound fixes them or `Any`, and the witnesses of supertraits it declares as
//! an enum of the runtime's generic at it and at the types that bound fixes of them.

use rydshift_ir::call::TraitId;
use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;

/// What an erased witness of a bound by a trait of the standard library's declares.
pub(crate) struct Erasure {
    /// The associated types of the trait's protocol beyond `Value`.
    pub(crate) types: &'static [&'static str],
    /// The witnesses of supertraits the protocol names as associated types.
    pub(crate) members: &'static [ErasedMember],
}

/// The witness of a supertrait an erased witness declares: `name`, the runtime's enum `runtime`
/// generic at the erased witness and at each of `types`, the associated types of the
/// supertrait's protocol the bound fixes.
pub(crate) struct ErasedMember {
    pub(crate) name: &'static str,
    pub(crate) runtime: &'static str,
    pub(crate) types: &'static [&'static str],
}

const PLAIN: Erasure = Erasure {
    types: &[],
    members: &[],
};

const OPERATOR: Erasure = Erasure {
    types: &["Rhs", "Output"],
    members: &[],
};

const UNARY: Erasure = Erasure {
    types: &["Output"],
    members: &[],
};

const ASSIGNMENT: Erasure = Erasure {
    types: &["Rhs"],
    members: &[],
};

/// The erasure of a bound by `trait_id`, where the runtime has one: none for a trait of the
/// crate's, whose forwarding enum the module writes, and for one of the standard library's whose
/// impls generic code reaches no other way than through what the impl's own type is.
pub(crate) fn erasure(trait_id: TraitId) -> Option<Erasure> {
    let TraitId::Std(standard) = trait_id else {
        return None;
    };
    Some(match standard {
        StdTrait::Clone
        | StdTrait::Copy
        | StdTrait::Hash
        | StdTrait::Default
        | StdTrait::ToString
        | StdTrait::Fmt(
            FmtTrait::Debug
            | FmtTrait::Display
            | FmtTrait::Octal
            | FmtTrait::LowerHex
            | FmtTrait::UpperHex
            | FmtTrait::Binary
            | FmtTrait::LowerExp
            | FmtTrait::UpperExp
            | FmtTrait::Pointer,
        ) => PLAIN,
        StdTrait::PartialEq | StdTrait::PartialOrd => Erasure {
            types: &["Other"],
            members: &[],
        },
        StdTrait::Ord => Erasure {
            types: &[],
            members: &[ErasedMember {
                name: "Comparing",
                runtime: "ErasedOrdComparing",
                types: &[],
            }],
        },
        StdTrait::Binary(
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr,
        ) => OPERATOR,
        StdTrait::Assign(
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr,
        ) => ASSIGNMENT,
        StdTrait::Unary(UnaryOp::Neg | UnaryOp::Not) => UNARY,
        StdTrait::From => Erasure {
            types: &["Source"],
            members: &[],
        },
        StdTrait::Into => Erasure {
            types: &["Target"],
            members: &[],
        },
        StdTrait::TryFrom => Erasure {
            types: &["Source", "Error"],
            members: &[],
        },
        StdTrait::TryInto => Erasure {
            types: &["Target", "Error"],
            members: &[],
        },
        StdTrait::FromStr => Erasure {
            types: &["Err"],
            members: &[],
        },
        StdTrait::View(ViewTrait::AsRef) | StdTrait::Deref => Erasure {
            types: &["Target"],
            members: &[],
        },
        StdTrait::View(ViewTrait::Borrow) => Erasure {
            types: &["Borrowed"],
            members: &[],
        },
        StdTrait::View(ViewTrait::AsMut) => Erasure {
            types: &["Lent"],
            members: &[],
        },
        StdTrait::View(ViewTrait::BorrowMut) => Erasure {
            types: &["Lent"],
            members: &[ErasedMember {
                name: "Bound0",
                runtime: "ErasedBorrowMutBorrow",
                types: &["Borrowed"],
            }],
        },
        StdTrait::DerefMut => Erasure {
            types: &["Lent"],
            members: &[ErasedMember {
                name: "Bound0",
                runtime: "ErasedDerefMutDeref",
                types: &["Target"],
            }],
        },
        StdTrait::Index => Erasure {
            types: &["Idx", "Output"],
            members: &[],
        },
        StdTrait::IndexMut => Erasure {
            types: &["Idx", "Lent"],
            members: &[ErasedMember {
                name: "Bound0",
                runtime: "ErasedIndexMutIndex",
                types: &["Output"],
            }],
        },
        StdTrait::Error => Erasure {
            types: &[],
            members: &[
                ErasedMember {
                    name: "Bound0",
                    runtime: "ErasedErrorDebug",
                    types: &[],
                },
                ErasedMember {
                    name: "Bound1",
                    runtime: "ErasedErrorDisplay",
                    types: &[],
                },
            ],
        },
        StdTrait::Binary(
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge,
        )
        | StdTrait::Assign(
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge,
        )
        | StdTrait::Iterator
        | StdTrait::DoubleEndedIterator
        | StdTrait::ExactSizeIterator
        | StdTrait::IntoIterator
        | StdTrait::FromIterator
        | StdTrait::Extend
        | StdTrait::Sum
        | StdTrait::Product
        | StdTrait::Future
        | StdTrait::Hasher
        | StdTrait::BuildHasher
        | StdTrait::FmtWrite
        | StdTrait::IoWrite
        | StdTrait::IoRead
        | StdTrait::BufRead
        | StdTrait::Seek
        | StdTrait::Termination
        | StdTrait::ToOwned
        | StdTrait::SliceIndex
        | StdTrait::RangeBounds
        | StdTrait::Any
        | StdTrait::Try
        | StdTrait::FromResidual
        | StdTrait::Residual
        | StdTrait::Eq
        | StdTrait::StructuralPartialEq
        | StdTrait::TrivialClone
        | StdTrait::Freeze
        | StdTrait::Tuple
        | StdTrait::FusedIterator
        | StdTrait::TrustedLen
        | StdTrait::Sized
        | StdTrait::MetaSized
        | StdTrait::Drop
        | StdTrait::Fn
        | StdTrait::FnMut
        | StdTrait::FnOnce
        | StdTrait::Destruct
        | StdTrait::Send
        | StdTrait::Sync
        | StdTrait::UnwindSafe
        | StdTrait::RefUnwindSafe
        | StdTrait::Unpin
        | StdTrait::ConstParamTy
        | StdTrait::DerefPure
        | StdTrait::AtomicPrimitive => return None,
    })
}
