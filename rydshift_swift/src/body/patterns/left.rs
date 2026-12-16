//! What a pattern leaves of the value it matches: a part with glue that no binding of it moves
//! out, which a temporary would drop as its statement ends.

use rydshift_ir::constructor::{StdConstructor, TaggedVariant};
use rydshift_ir::expression::StdField;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type, Tys};

use crate::body::Lowering;
use crate::body::adts::standard::entry_held;

impl Lowering<'_, '_> {
    /// Whether matching `pattern` against a value of `ty` leaves a part of it with glue that the
    /// pattern does not move out.
    pub(crate) fn leaves_glue(&self, pattern: &Pattern, ty: &Type, span: SpanId) -> Option<bool> {
        let glue = || self.module.has_glue(ty, span);
        Some(match pattern {
            Pattern::Binding {
                read: BindingRead::Move | BindingRead::Relocated(_),
                ..
            }
            | Pattern::BindingAt {
                read: BindingRead::Move | BindingRead::Relocated(_),
                ..
            }
            | Pattern::Never
            | Pattern::Literal { .. }
            | Pattern::Range { .. } => false,
            Pattern::Binding { .. } | Pattern::BindingAt { .. } | Pattern::Wildcard => glue()?,
            Pattern::Or { alternatives, .. } => {
                for alternative in alternatives {
                    if self.leaves_glue(alternative, ty, span)? {
                        return Some(true);
                    }
                }
                false
            }
            Pattern::Tuple(fields) => {
                let Type::Tuple(parts) = ty else {
                    return glue();
                };
                for (index, part) in parts.iter().enumerate() {
                    let left = match fields.iter().find(|(field, _)| *field == index) {
                        Some((_, field)) => self.leaves_glue(field, part, span)?,
                        None => self.module.has_glue(part, span)?,
                    };
                    if left {
                        return Some(true);
                    }
                }
                false
            }
            Pattern::StdAdt {
                constructor,
                fields,
                ty: matched,
            } => {
                let arguments = if let Type::Std(_, arguments) = matched.peel_references() {
                    arguments.as_slice()
                } else {
                    &[]
                };
                // An `Output` or a `Child` leaves each field its pattern does not move out.
                if let StdConstructor::Process(held) = constructor {
                    for standard in StdField::process_fields(*held) {
                        let Some(part) = standard.process_type() else {
                            return glue();
                        };
                        let named = fields.iter().find(|(field, _)| {
                            StdField::of_process(*held, *field) == Some(*standard)
                        });
                        let left = match named {
                            Some((_, field)) => self.leaves_glue(field, &part, span)?,
                            None => self.module.has_glue(&part, span)?,
                        };
                        if left {
                            return Some(true);
                        }
                    }
                    return Some(false);
                }
                // What the variant holds, which is all it may hold with glue: a borrowed `Cow`
                // holds a borrow, and an entry's variant the entry, as its variant's type.
                let payload = match constructor {
                    StdConstructor::OptionSome
                    | StdConstructor::ResultOk
                    | StdConstructor::Reverse
                    | StdConstructor::SendError
                    | StdConstructor::Wrapping
                    | StdConstructor::Saturating
                    | StdConstructor::AssertUnwindSafe
                    | StdConstructor::Tagged(
                        TaggedVariant::PollReady
                        | TaggedVariant::BoundIncluded
                        | TaggedVariant::BoundExcluded
                        | TaggedVariant::IpV4
                        | TaggedVariant::SocketV4,
                    ) => arguments.first().cloned(),
                    StdConstructor::Tagged(TaggedVariant::IpV6 | TaggedVariant::SocketV6) => {
                        arguments.get(1).cloned()
                    }
                    StdConstructor::Tagged(TaggedVariant::SeekStart) => {
                        Some(Type::Int(IntType::U64))
                    }
                    StdConstructor::Tagged(TaggedVariant::SeekEnd | TaggedVariant::SeekCurrent) => {
                        Some(Type::Int(IntType::I64))
                    }
                    StdConstructor::Tagged(TaggedVariant::TryLockPoisoned) => Some(Type::Std(
                        StdType::PoisonError,
                        Tys::new(arguments.to_vec()),
                    )),
                    StdConstructor::ResultErr | StdConstructor::Tagged(TaggedVariant::CowOwned) => {
                        arguments.get(1).cloned()
                    }
                    StdConstructor::EntryOccupied(map) => {
                        entry_held(*map, EntryVariant::Occupied, arguments)
                    }
                    StdConstructor::EntryVacant(map) => {
                        entry_held(*map, EntryVariant::Vacant, arguments)
                    }
                    StdConstructor::OptionNone
                    | StdConstructor::Tagged(
                        TaggedVariant::PollPending
                        | TaggedVariant::BoundUnbounded
                        | TaggedVariant::CowBorrowed
                        | TaggedVariant::TryLockWouldBlock
                        | TaggedVariant::ComponentPrefix
                        | TaggedVariant::ComponentRootDir
                        | TaggedVariant::ComponentCurDir
                        | TaggedVariant::ComponentParentDir
                        | TaggedVariant::ComponentNormal
                        | TaggedVariant::PrefixVerbatim
                        | TaggedVariant::PrefixVerbatimUnc
                        | TaggedVariant::PrefixVerbatimDisk
                        | TaggedVariant::PrefixDeviceNs
                        | TaggedVariant::PrefixUnc
                        | TaggedVariant::PrefixDisk
                        | TaggedVariant::VarErrorNotPresent
                        | TaggedVariant::VarErrorNotUnicode
                        | TaggedVariant::FsTryLockError
                        | TaggedVariant::FsTryLockWouldBlock
                        | TaggedVariant::FromBytesInteriorNul
                        | TaggedVariant::FromBytesNotNulTerminated,
                    )
                    | StdConstructor::OrderingLess
                    | StdConstructor::OrderingEqual
                    | StdConstructor::OrderingGreater
                    | StdConstructor::PhantomData
                    | StdConstructor::AtomicOrdering(_)
                    | StdConstructor::MulticastScope(_)
                    | StdConstructor::IoErrorKind(_)
                    | StdConstructor::FpCategory(_)
                    | StdConstructor::IntErrorKind(_)
                    | StdConstructor::Delimiter(_)
                    | StdConstructor::Spacing(_) => None,
                    StdConstructor::Alignment(_)
                    | StdConstructor::AssertEq
                    | StdConstructor::AssertNe
                    | StdConstructor::AssertMatch
                    | StdConstructor::RangeFull
                    | StdConstructor::FmtError
                    | StdConstructor::Process(_) => return glue(),
                };
                match (payload, fields.first()) {
                    (Some(payload), Some((_, field))) => self.leaves_glue(field, &payload, span)?,
                    (Some(payload), None) => self.module.has_glue(&payload, span)?,
                    (None, _) => false,
                }
            }
            Pattern::Adt {
                symbol,
                variant,
                fields,
                ty: matched,
            } => {
                let Some(adt) = self.module.context.index.adt(*symbol) else {
                    return glue();
                };
                // A destructor of its own runs on what is left whatever the pattern takes.
                let (None, Some(declared), Type::Adt(_, arguments, constants)) = (
                    adt.destructor,
                    adt.fields()
                        .and_then(|declared| declared.variants.get(*variant)),
                    matched.peel_references(),
                ) else {
                    return glue();
                };
                for (index, field) in declared.fields.iter().enumerate() {
                    let part = adt.field_type(&field.ty, arguments, constants);
                    let left = match fields.iter().find(|(matched, _)| *matched == index) {
                        Some((_, pattern)) => self.leaves_glue(pattern, &part, span)?,
                        None => self.module.has_glue(&part, span)?,
                    };
                    if left {
                        return Some(true);
                    }
                }
                false
            }
            Pattern::Slice { .. } | Pattern::Deref { .. } | Pattern::DerefCall { .. } => glue()?,
        })
    }
}
