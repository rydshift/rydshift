//! What is owned beside a borrow in a value an export lends by value.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{Ty, TyCtxt, TyKind};
use rydshift_ir::std_item::StdType;

use super::normalized::field_type;
use super::{borrows, std_type_of};

/// The first value in `ty`, lent by value, that is owned beside what it borrows: none behind a
/// reference, nor a number, nor what a tuple, an option, or a struct or an enum that borrows
/// holds, at any depth. `seen` is the structs and enums looked into.
pub(super) fn owned_in<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    seen: &mut Vec<DefId>,
) -> Option<Ty<'tcx>> {
    match ty.kind() {
        TyKind::Ref(..)
        | TyKind::Bool
        | TyKind::Char
        | TyKind::Int(_)
        | TyKind::Uint(_)
        | TyKind::Float(_) => None,
        TyKind::Tuple(fields) => fields.iter().find_map(|field| owned_in(tcx, field, seen)),
        TyKind::Adt(_, arguments) if std_type_of(tcx, ty) == Some(StdType::Option) => arguments
            .types()
            .find_map(|argument| owned_in(tcx, argument, seen)),
        // What owns nothing beyond itself is lent as itself, as a number is, and a marker holds
        // nothing.
        TyKind::Adt(..)
            if matches!(
                std_type_of(tcx, ty),
                Some(
                    StdType::Ordering
                        | StdType::ExitCode
                        | StdType::PhantomData
                        | StdType::Duration
                        | StdType::IpAddr
                        | StdType::Ipv4Addr
                        | StdType::Ipv6Addr
                        | StdType::SocketAddr
                        | StdType::SocketAddrV4
                        | StdType::SocketAddrV6
                )
            ) =>
        {
            None
        }
        TyKind::Adt(adt, arguments) if borrows(ty) => {
            if seen.contains(&adt.did()) {
                return None;
            }
            seen.push(adt.did());
            adt.all_fields()
                .find_map(|field| owned_in(tcx, field_type(tcx, field, arguments), seen))
        }
        _ if borrows(ty) => None,
        _ => Some(ty),
    }
}
