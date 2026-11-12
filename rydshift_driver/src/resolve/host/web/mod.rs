//! The web's bindings: what a call of one is, and how each value crosses.

mod adts;
mod call;
mod conversion;
mod instances;
pub(in crate::resolve) mod messages;
mod worker;

use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::host::HostType;
use rydshift_ir::host::web::{WebClass, WebType};
use rydshift_ir::types::Type;

use super::HostTypeKind;
use crate::resolve::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// The web's type `kind` is, at `args`.
    pub(super) fn web_type(
        &self,
        kind: HostTypeKind,
        args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Type {
        Type::Host(Box::new(HostType::Web(match kind {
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
                    return Type::Never;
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
}
