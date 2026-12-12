//! What the codec of a type generic over types requires: the codec of each parameter its fields
//! hold, and of each type they hold whose own impls require something else than that.

use std::collections::BTreeSet;

use rustc_middle::ty::{
    AdtDef, GenericArgKind, GenericArgs, Ty, TyKind, TypeFlags, TypeVisitableExt,
};
use rydshift_ir::island::classification::records::Writer;

use super::super::Crosser;
use super::STANDARD_CRATES;
use super::named::{read_parameters, sealed};

/// How many types `required_of` looks into: a type whose fields hold it at ever larger arguments
/// has no end to them.
const WALKED: usize = 4096;

/// What the impls of a record's codec require the codec of.
#[derive(Default)]
pub(super) struct Required {
    /// The type parameters, by their indices.
    pub(super) read: BTreeSet<u32>,
    /// The other types, each as the crate that writes the codec names it.
    pub(super) through: Vec<String>,
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// What the fields of `adt` require, as the crate whose codec is being walked writes them: a
    /// field of a type that crate writes requires what that type's fields do, and one only its
    /// own crate can build, or an associated type of a parameter, its own codec.
    pub(super) fn required_of(&self, adt: AdtDef<'tcx>) -> Required {
        let tcx = self.tcx();
        let identity = GenericArgs::identity_for_item(tcx, adt.did());
        let mut required = Required::default();
        if identity.types().next().is_none() {
            return required;
        }
        let mut through = BTreeSet::new();
        let mut seen = vec![Ty::new_adt(tcx, adt, identity)];
        let mut pending: Vec<Ty<'tcx>> = adt
            .all_fields()
            .map(|field| field.ty(tcx, identity).skip_normalization())
            .collect();
        while let Some(field) = pending.pop() {
            let mut parts = field.walk();
            while let Some(part) = parts.next() {
                let Some(part) = part.as_type() else {
                    continue;
                };
                if !part.has_type_flags(TypeFlags::HAS_TY_PARAM) {
                    parts.skip_current_subtree();
                    continue;
                }
                match part.kind() {
                    TyKind::Param(parameter) => {
                        required.read.insert(parameter.index);
                    }
                    TyKind::Alias(..) => {
                        parts.skip_current_subtree();
                        through.insert(self.writer_type(part));
                    }
                    // A function holds no value of the types it names.
                    TyKind::FnPtr(..) | TyKind::FnDef(..) | TyKind::Dynamic(..) => {
                        parts.skip_current_subtree();
                    }
                    TyKind::Adt(inner, _) if inner.is_phantom_data() => {
                        parts.skip_current_subtree();
                    }
                    TyKind::Adt(inner, arguments)
                        if !STANDARD_CRATES
                            .contains(&tcx.crate_name(inner.did().krate).as_str()) =>
                    {
                        parts.skip_current_subtree();
                        let kept = self
                            .resolver
                            .symbol_of(inner.did())
                            .is_some_and(|symbol| self.may_keep(symbol));
                        if kept {
                            continue;
                        }
                        if self.bridges(*inner) {
                            through.insert(self.writer_type(part));
                        } else if seen.len() >= WALKED {
                            required.read = read_parameters(tcx, adt.did());
                            required.through = through.into_iter().collect();
                            return required;
                        } else if !seen.contains(&part) {
                            seen.push(part);
                            pending.extend(
                                inner
                                    .all_fields()
                                    .map(|field| field.ty(tcx, arguments).skip_normalization()),
                            );
                        }
                    }
                    _ => {}
                }
            }
        }
        required.through = through.into_iter().collect();
        required
    }

    /// Whether the crate whose codec is being walked writes `adt` through its own crate's codec.
    fn bridges(&self, adt: AdtDef<'tcx>) -> bool {
        let tcx = self.tcx();
        let declares = match &self.writer {
            Writer::Own => false,
            Writer::Linked { crate_name, .. } => {
                tcx.crate_name(adt.did().krate).as_str() == crate_name
            }
        };
        !adt.did().is_local() && !declares && sealed(tcx, adt)
    }

    /// `ty` as the crate whose codec is being walked names it.
    pub(super) fn writer_type(&self, ty: Ty<'tcx>) -> String {
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return self.writer_text(&|| ty.to_string());
        };
        let tcx = self.tcx();
        let path = self.writer_path(adt.did());
        // What a parameter defaults to may be named by no stable path.
        let arguments: Vec<String> = tcx
            .generics_of(adt.did())
            .own_args_no_defaults(tcx, arguments)
            .iter()
            .map(|argument| match argument.kind() {
                GenericArgKind::Lifetime(lifetime) => lifetime.to_string(),
                GenericArgKind::Type(argument) => self.writer_type(argument),
                GenericArgKind::Const(constant) => self.writer_text(&|| constant.to_string()),
            })
            .collect();
        if arguments.is_empty() {
            path
        } else {
            format!("{path}<{}>", arguments.join(", "))
        }
    }
}
