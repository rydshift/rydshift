//! Items a crate declares with a platform's attribute (`#[rydshift_tool::web(..)]`,
//! `#[rydshift_tool::apple(..)]`): the platform's types, and functions that are operations on the
//! platform. None of them is translated; a call of one is the operation, where the back end
//! reaches the platform.

mod apple;
mod attribute;
pub(in crate::resolve) mod web;

use std::collections::BTreeSet;

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty, Unnormalized};
use rustc_span::Span;
use rydshift_ir::host::HostPlatform;
use rydshift_ir::need::Need;
use rydshift_ir::types::Type;

use super::Resolver;
pub(in crate::resolve) use attribute::{
    AppleItem, HostItem, HostTypeKind, WebItem, has_host_attribute,
};

impl<'tcx> Resolver<'tcx> {
    /// Whether `def_id` is a struct whose values are the platform's own.
    pub(in crate::resolve) fn is_host_type(&self, def_id: DefId) -> bool {
        matches!(
            self.host_item(def_id),
            Some(HostItem::Web(WebItem::Type(_)) | HostItem::Apple(AppleItem::Type(_)))
        )
    }

    /// Whether `def_id` is a function whose body is the platform's: an operation on the platform,
    /// or a requirement of a protocol, which only the platform calls where an impl leaves it out.
    pub(in crate::resolve) fn is_binding(&self, def_id: DefId) -> bool {
        matches!(
            self.host_item(def_id),
            Some(
                HostItem::Web(WebItem::Binding(_))
                    | HostItem::Apple(
                        AppleItem::Binding(_)
                            | AppleItem::Adapting(_)
                            | AppleItem::Requirement { .. }
                    )
            )
        )
    }

    /// The type of the platform `def_id` is at `args`, when it is one.
    pub(in crate::resolve) fn host_type(
        &self,
        def_id: DefId,
        args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<Type> {
        match self.host_item(def_id)? {
            HostItem::Web(WebItem::Type(kind)) => {
                Some(if self.reaches(HostPlatform::Web, def_id, span) {
                    self.web_type(kind, args, span)
                } else {
                    Type::Never
                })
            }
            HostItem::Apple(AppleItem::Type(kind)) => {
                Some(if self.reaches(HostPlatform::Apple, def_id, span) {
                    self.swift_type(def_id, kind, args, span)
                } else {
                    Type::Never
                })
            }
            HostItem::Web(_) | HostItem::Apple(_) | HostItem::Rejected => None,
        }
    }

    /// Whether the back end reaches `platform`, whose binding `def_id` is: reported at `span`
    /// where it does not.
    pub(in crate::resolve) fn reaches(
        &self,
        platform: HostPlatform,
        def_id: DefId,
        span: Span,
    ) -> bool {
        if self.reach.hosts.contains(&platform) {
            return true;
        }
        let reached: Vec<&str> = self
            .reach
            .hosts
            .iter()
            .map(|host| host.described())
            .collect();
        self.error_with_help(
            span,
            format!(
                "rydshift: `{}` is a binding of {}, which the `{}` back end does not reach",
                self.tcx.def_path_str(def_id),
                platform.described(),
                self.reach.backend
            ),
            match reached.as_slice() {
                [] => format!(
                    "the `{}` back end reaches no platform's bindings",
                    self.reach.backend
                ),
                _ => format!(
                    "the `{}` back end reaches the bindings of {}",
                    self.reach.backend,
                    reached.join(" and ")
                ),
            },
        );
        false
    }
}

impl<'tcx> Resolver<'tcx> {
    /// `ty` with its aliases normalized where they can be.
    pub(in crate::resolve) fn normalized(&self, ty: Ty<'tcx>) -> Ty<'tcx> {
        self.tcx
            .try_normalize_erasing_regions(self.typing_env(), Unnormalized::new_wip(ty))
            .unwrap_or(ty)
    }

    fn crosses_not<T>(&self, ty: Ty<'tcx>, span: Span) -> Option<T> {
        self.error(
            span,
            format!("rydshift: a value of `{ty}` does not cross to the platform"),
        );
        None
    }
}

/// What the back end reaches, by its name: the platforms whose bindings it calls, and the needs
/// its language expresses, which are resolved as any other construct is.
pub struct Reach {
    pub backend: String,
    pub hosts: BTreeSet<HostPlatform>,
    pub expresses: BTreeSet<Need>,
    /// How generic code is handed the layouts it sorts by (`layouts/composed.rs`).
    pub layouts: rydshift_ir::backend::LayoutHanding,
}
