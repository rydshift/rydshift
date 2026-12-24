//! Places that lie where they do for as long as the program runs: a borrow rustc promotes to a
//! constant of its own, in a static of the module's, and a static whose address the crate reads,
//! in the place made beside it (`items::constants::static_place`).

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::SpanId;

use super::super::Lowering;
use super::super::references::without_copy;
use super::{raw, unsigned};
use crate::items::constants::static_place_name;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;

impl crate::SwiftCodegen<'_> {
    /// Where the borrow at `span`, of `size` bytes, lies where rustc promotes it to a constant of
    /// its own: in a static of the module's, as Rust's is one wherever the borrow is made.
    pub(crate) fn promoted_place(&self, span: SpanId, size: u64) -> SwiftExpression {
        let name = format!("promoted{}_{}", span.krate.0, span.index);
        let mut places = self.promoted_places.borrow_mut();
        if !places.iter().any(|(promoted, _)| *promoted == span) {
            places.push((
                span,
                crate::swift::Declaration::Static {
                    name: name.clone(),
                    ty: Runtime::PlaceAddress.ty(Vec::new()),
                    value: raw("storage").call(vec![unsigned(size)]),
                },
            ));
        }
        let namespace = crate::paths::namespace(self.module);
        match namespace.split_first() {
            Some((root, rest)) => rest
                .iter()
                .chain(std::iter::once(&name))
                .fold(SwiftExpression::name(root), |path, member| {
                    path.member(member)
                }),
            None => SwiftExpression::name(&name),
        }
    }

    /// The statics the module's promoted borrows lie in.
    pub(crate) fn promoted_place_declarations(&self) -> Vec<crate::swift::Declaration> {
        self.promoted_places
            .take()
            .into_iter()
            .map(|(_, declaration)| declaration)
            .collect()
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The place of the static `read`, a reference rustc reads a static through, where the crate
    /// reads the address of its type: its `MutRef`, a static of the module beside it.
    pub(crate) fn static_place(&self, read: &Expression) -> Option<SwiftExpression> {
        let ExpressionKind::Static(symbol) = &without_copy(read).kind else {
            return None;
        };
        if !self.module.held_reference(&read.ty) {
            return None;
        }
        let context = self.module.context;
        let mut path = context.index.path(context.krate, *symbol)?;
        let last = path.last_mut()?;
        *last = static_place_name(*symbol);
        SwiftExpression::qualified(&path)
    }

    /// Where the static `read` is lies, where it has a place (`static_place`).
    pub(super) fn static_address(&self, read: &Expression) -> Option<SwiftExpression> {
        Some(raw("placeAddress").call(vec![self.static_place(read)?]))
    }
}
