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
    /// The associated types, each by its path from the witness, the bound must fix: the items an
    /// erased witness of an iterator trait gives as the impl's, which are the same type.
    pub(crate) fixed: &'static [&'static [&'static str]],
    /// The associated types the bound must leave open: what the erased witness holds as `Any`
    /// as it holds the value itself.
    pub(crate) open: &'static [&'static str],
    /// Of an iterator trait whose witness names its impl of `Iterator` as `Bound0`, the runtime's
    /// function that reaches that impl's witness from the trait's: every such bound of one type
    /// names the same erased iterator, as generic code bound by two of them asks.
    pub(crate) iterated: Option<&'static str>,
}

impl Erasure {
    /// Why the runtime's erased witness forwards no bound whose associated types `found` gives,
    /// each by its path from the witness, where it forwards none: one it must fix is open, or one
    /// it holds as `Any` fixed.
    pub(crate) fn unmet<Fixed>(&self, found: impl Fn(&[&str]) -> Option<Fixed>) -> Option<String> {
        if let Some(name) = self
            .fixed
            .iter()
            .find(|path| found(path).is_none())
            .and_then(|path| path.last())
        {
            return Some(format!("that leaves its `{name}` unfixed"));
        }
        self.open
            .iter()
            .find(|name| found(&[name]).is_some())
            .map(|name| format!("that fixes its `{name}`"))
    }
}

/// The witness of a supertrait an erased witness declares: `name`, the runtime's enum `runtime`
/// generic at the erased witness and at each of `types`, the associated types of the
/// supertrait's protocol the bound fixes.
pub(crate) struct ErasedMember {
    pub(crate) name: &'static str,
    pub(crate) runtime: &'static str,
    pub(crate) types: &'static [&'static str],
}

/// An erasure that declares `types` and no witness of a supertrait.
const fn of(types: &'static [&'static str]) -> Erasure {
    Erasure {
        types,
        members: &[],
        fixed: &[],
        open: &[],
        iterated: None,
    }
}

const PLAIN: Erasure = of(&[]);

const OPERATOR: Erasure = of(&["Rhs", "Output"]);

const UNARY: Erasure = of(&["Output"]);

const ASSIGNMENT: Erasure = of(&["Rhs"]);

/// An iterator trait other than `Iterator` itself, whose witness names its impl of `Iterator` as
/// `Bound0`: the runtime's erased witness of that, `member`, of the items the bound fixes, which
/// `iterated` reaches.
const fn beside_iterator(member: &'static [ErasedMember], iterated: &'static str) -> Erasure {
    Erasure {
        types: &[],
        members: member,
        fixed: &[&["Bound0", "Item"]],
        open: &[],
        iterated: Some(iterated),
    }
}

const DOUBLE_ENDED: Erasure = beside_iterator(
    &[ErasedMember {
        name: "Bound0",
        runtime: "ErasedDoubleEndedIteratorIterator",
        types: &["Item"],
    }],
    "erasedIteratorOfBack",
);

const EXACT_SIZE: Erasure = beside_iterator(
    &[ErasedMember {
        name: "Bound0",
        runtime: "ErasedExactSizeIteratorIterator",
        types: &["Item"],
    }],
    "erasedIteratorOfExact",
);

/// A trait made of, or that takes in, the items of an iterator, `A`, which its bound names.
const ITEMS: Erasure = Erasure {
    fixed: &[&["A"]],
    ..of(&["A"])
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
        StdTrait::PartialEq | StdTrait::PartialOrd => of(&["Other"]),
        StdTrait::Ord => Erasure {
            members: &[ErasedMember {
                name: "Comparing",
                runtime: "ErasedOrdComparing",
                types: &[],
            }],
            ..PLAIN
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
        StdTrait::From => of(&["Source"]),
        StdTrait::Into => of(&["Target"]),
        StdTrait::TryFrom => of(&["Source", "Error"]),
        StdTrait::TryInto => of(&["Target", "Error"]),
        StdTrait::FromStr => of(&["Err"]),
        StdTrait::View(ViewTrait::AsRef) | StdTrait::Deref => of(&["Target"]),
        StdTrait::View(ViewTrait::Borrow) => of(&["Borrowed"]),
        StdTrait::View(ViewTrait::AsMut) => of(&["Lent"]),
        StdTrait::View(ViewTrait::BorrowMut) => Erasure {
            members: &[ErasedMember {
                name: "Bound0",
                runtime: "ErasedBorrowMutBorrow",
                types: &["Borrowed"],
            }],
            ..of(&["Lent"])
        },
        StdTrait::DerefMut => Erasure {
            members: &[ErasedMember {
                name: "Bound0",
                runtime: "ErasedDerefMutDeref",
                types: &["Target"],
            }],
            ..of(&["Lent"])
        },
        StdTrait::Index => of(&["Idx", "Output"]),
        StdTrait::IndexMut => Erasure {
            members: &[ErasedMember {
                name: "Bound0",
                runtime: "ErasedIndexMutIndex",
                types: &["Output"],
            }],
            ..of(&["Idx", "Lent"])
        },
        StdTrait::Iterator => Erasure {
            fixed: &[&["Item"]],
            ..of(&["Item"])
        },
        StdTrait::DoubleEndedIterator => DOUBLE_ENDED,
        StdTrait::ExactSizeIterator => EXACT_SIZE,
        StdTrait::IntoIterator => Erasure {
            types: &["Item", "IntoIter"],
            members: &[ErasedMember {
                name: "IntoIterBound0",
                runtime: "ErasedIntoIteratorIterator",
                types: &[],
            }],
            fixed: &[&["Item"]],
            open: &["IntoIter"],
            iterated: None,
        },
        StdTrait::Extend | StdTrait::FromIterator | StdTrait::Sum | StdTrait::Product => ITEMS,
        StdTrait::Error => Erasure {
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
            ..PLAIN
        },
        StdTrait::Binary(
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge,
        )
        | StdTrait::Assign(
            BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge,
        )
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
