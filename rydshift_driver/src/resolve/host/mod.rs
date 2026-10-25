//! Items a crate declares with `#[rydshift::host(..)]`: the platform's types, and functions
//! that are operations on the platform. None of them is translated; a call of one is the
//! operation.

mod adts;
mod attribute;
mod call;
mod conversion;
mod worker;

use rustc_hir::def_id::DefId;
use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::types::{HostClass, HostType, Type};

use super::Resolver;
pub(in crate::resolve) use attribute::{HostItem, HostTypeKind};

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
        Some(Type::Host(match kind {
            HostTypeKind::Interface(name) => HostType::Interface(name),
            HostTypeKind::Value => HostType::Value,
            HostTypeKind::Function => HostType::Function,
            HostTypeKind::Promise => match args.types().next() {
                Some(settled) => HostType::Runtime {
                    class: HostClass::Promise,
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
            HostTypeKind::Worker(class) => HostType::Runtime {
                class,
                arguments: args
                    .types()
                    .map(|argument| self.resolve_type(argument, span))
                    .collect(),
            },
        }))
    }
}
