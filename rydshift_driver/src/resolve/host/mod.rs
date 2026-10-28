//! Items a crate declares with a platform's attribute (`#[rydshift_tool::web(..)]`): the
//! platform's types, and functions that are operations on the platform. None of them is
//! translated; a call of one is the operation, where the back end reaches the platform.

mod attribute;
mod web;

use std::collections::BTreeSet;

use rustc_hir::def_id::DefId;
use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::host::web::{WebClass, WebType};
use rydshift_ir::host::{HostPlatform, HostType};
use rydshift_ir::types::Type;

use super::Resolver;
pub(in crate::resolve) use attribute::{HostItem, HostTypeKind, has_host_attribute};

impl<'tcx> Resolver<'tcx> {
    /// Whether `def_id` is a struct whose values are the platform's own.
    pub(in crate::resolve) fn is_host_type(&self, def_id: DefId) -> bool {
        matches!(self.host_item(def_id), Some(HostItem::Type(_)))
    }

    /// The type of the platform `def_id` is at `args`, when it is one.
    pub(in crate::resolve) fn host_type(
        &self,
        def_id: DefId,
        args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<Type> {
        let Some(HostItem::Type(kind)) = self.host_item(def_id) else {
            return None;
        };
        if !self.reaches(HostPlatform::Web, def_id, span) {
            return Some(Type::Never);
        }
        Some(Type::Host(HostType::Web(match kind {
            HostTypeKind::Interface(name) => WebType::Interface(name),
            HostTypeKind::Value => WebType::Value,
            HostTypeKind::Function => WebType::Function,
            HostTypeKind::Promise => match args.types().next() {
                Some(settled) => WebType::Runtime {
                    class: WebClass::Promise,
                    arguments: vec![self.resolve_type(settled, span)],
                },
                None => {
                    self.error(
                        span,
                        "rydshift: the crate's promise future names what it settles to",
                    );
                    return Some(Type::Never);
                }
            },
            HostTypeKind::Worker(class) => WebType::Runtime {
                class,
                arguments: args
                    .types()
                    .map(|argument| self.resolve_type(argument, span))
                    .collect(),
            },
        })))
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

/// The back end's platforms, by its name.
pub struct Reach {
    pub backend: String,
    pub hosts: BTreeSet<HostPlatform>,
}
