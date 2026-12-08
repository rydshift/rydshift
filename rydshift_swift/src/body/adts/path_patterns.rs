//! The patterns of `path::Component`, `path::Prefix`, `env::VarError`, `fs::TryLockError` and
//! `ffi::FromBytesWithNulError`:
//! the runtime's enums, whose `variant` is their variant's place in Rust's declaration and whose
//! members give what a variant holds.

use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type, Tys};

use crate::body::Lowering;
use crate::body::patterns::Matched;
use crate::swift::{Expression as SwiftExpression, Literal};

/// The place of a variant of `Component` or `Prefix` in Rust's declaration of its enum.
pub(super) const fn path_variant(variant: TaggedVariant) -> Option<u128> {
    Some(match variant {
        TaggedVariant::ComponentPrefix
        | TaggedVariant::PrefixVerbatim
        | TaggedVariant::VarErrorNotPresent
        | TaggedVariant::FsTryLockError
        | TaggedVariant::FromBytesInteriorNul => 0,
        TaggedVariant::ComponentRootDir
        | TaggedVariant::PrefixVerbatimUnc
        | TaggedVariant::VarErrorNotUnicode
        | TaggedVariant::FsTryLockWouldBlock
        | TaggedVariant::FromBytesNotNulTerminated => 1,
        TaggedVariant::ComponentCurDir | TaggedVariant::PrefixVerbatimDisk => 2,
        TaggedVariant::ComponentParentDir | TaggedVariant::PrefixDeviceNs => 3,
        TaggedVariant::ComponentNormal | TaggedVariant::PrefixUnc => 4,
        TaggedVariant::PrefixDisk => 5,
        TaggedVariant::PollReady
        | TaggedVariant::PollPending
        | TaggedVariant::BoundIncluded
        | TaggedVariant::BoundExcluded
        | TaggedVariant::BoundUnbounded
        | TaggedVariant::CowBorrowed
        | TaggedVariant::CowOwned
        | TaggedVariant::TryLockPoisoned
        | TaggedVariant::TryLockWouldBlock
        | TaggedVariant::IpV4
        | TaggedVariant::IpV6
        | TaggedVariant::SocketV4
        | TaggedVariant::SocketV6
        | TaggedVariant::SeekStart
        | TaggedVariant::SeekEnd
        | TaggedVariant::SeekCurrent => return None,
    })
}

/// What a field of a variant of `Component` or `Prefix` holds.
#[derive(Clone, Copy)]
enum Held {
    Text,
    Disk,
    Prefix,
    /// The `OsString` a `VarError` holds.
    Buffer,
    /// The `io::Error` a `TryLockError` holds.
    Error,
    /// The position of the interior nul a `FromBytesWithNulError` holds.
    Position,
}

impl Held {
    fn ty(self) -> Type {
        match self {
            Self::Text => Type::Reference {
                mutable: false,
                pointee: Ty::new(Type::Std(
                    StdType::Path(PathType::OsStr),
                    Tys::new(Vec::new()),
                )),
            },
            Self::Disk => Type::Int(IntType::U8),
            Self::Prefix => Type::Std(
                StdType::Path(PathType::PrefixComponent),
                Tys::new(Vec::new()),
            ),
            Self::Buffer => Type::Std(StdType::Path(PathType::OsString), Tys::new(Vec::new())),
            Self::Error => Type::Std(StdType::IoError, Tys::new(Vec::new())),
            Self::Position => Type::Int(IntType::Usize),
        }
    }
}

/// Each field `variant` holds: the member of the runtime's enum that reads it, and what it is.
const fn variant_fields(variant: TaggedVariant) -> &'static [(&'static str, Held)] {
    match variant {
        TaggedVariant::ComponentPrefix => &[("prefixValue", Held::Prefix)],
        TaggedVariant::ComponentNormal => &[("normalValue", Held::Text)],
        TaggedVariant::PrefixVerbatim | TaggedVariant::PrefixDeviceNs => &[("text", Held::Text)],
        TaggedVariant::PrefixVerbatimUnc | TaggedVariant::PrefixUnc => {
            &[("text", Held::Text), ("share", Held::Text)]
        }
        TaggedVariant::PrefixVerbatimDisk | TaggedVariant::PrefixDisk => &[("disk", Held::Disk)],
        TaggedVariant::VarErrorNotUnicode => &[("notUnicodeValue", Held::Buffer)],
        TaggedVariant::FsTryLockError => &[("errorValue", Held::Error)],
        TaggedVariant::FromBytesInteriorNul => &[("interiorNulValue", Held::Position)],
        TaggedVariant::ComponentRootDir
        | TaggedVariant::ComponentCurDir
        | TaggedVariant::ComponentParentDir
        | TaggedVariant::VarErrorNotPresent
        | TaggedVariant::FsTryLockWouldBlock
        | TaggedVariant::FromBytesNotNulTerminated
        | TaggedVariant::PollReady
        | TaggedVariant::PollPending
        | TaggedVariant::BoundIncluded
        | TaggedVariant::BoundExcluded
        | TaggedVariant::BoundUnbounded
        | TaggedVariant::CowBorrowed
        | TaggedVariant::CowOwned
        | TaggedVariant::TryLockPoisoned
        | TaggedVariant::TryLockWouldBlock
        | TaggedVariant::IpV4
        | TaggedVariant::IpV6
        | TaggedVariant::SocketV4
        | TaggedVariant::SocketV6
        | TaggedVariant::SeekStart
        | TaggedVariant::SeekEnd
        | TaggedVariant::SeekCurrent => &[],
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The pattern of `variant`, of `Component` or `Prefix`, at `place`: its variant compared,
    /// then each field's pattern of what the variant holds there.
    pub(super) fn path_pattern(
        &mut self,
        variant: TaggedVariant,
        index: u128,
        fields: &'ir [(usize, Pattern)],
        place: SwiftExpression,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        matched.condition(SwiftExpression::Binary {
            operator: "==",
            lhs: Box::new(place.clone().member("variant")),
            rhs: Box::new(SwiftExpression::Literal(Literal::Integer {
                magnitude: index,
                negative: false,
            })),
        });
        for (field, pattern) in fields {
            let Some((member, held)) = variant_fields(variant).get(*field) else {
                self.module.error(
                    span,
                    "rydshift: a pattern of a payload its variant does not hold",
                );
                return None;
            };
            self.pattern(
                pattern,
                place.clone().member(member),
                &held.ty(),
                span,
                matched,
            )?;
        }
        Some(())
    }
}
