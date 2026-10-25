//! `format_args!`'s template, which the macro writes as a byte string the call decodes.

use rustc_ast::LitKind;
use rustc_middle::thir::{ExprId, ExprKind};
use rydshift_ir::expression::ExpressionKind;

use super::super::body::BodyResolver;
use super::super::format::decode;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// `Arguments::new(template, &[arguments])` with its template decoded.
    pub(super) fn format_arguments(&mut self, args: &[ExprId]) -> Option<ExpressionKind> {
        let (template, arguments) = match args {
            [template, arguments] => (*template, *arguments),
            _ => return None,
        };
        let template = decode(&self.byte_string(template)?)?;
        Some(ExpressionKind::FormatArguments {
            template,
            arguments: Box::new(self.expr(arguments)),
        })
    }

    /// The bytes of a byte-string literal, through scopes, borrows and derefs.
    fn byte_string(&self, id: ExprId) -> Option<Vec<u8>> {
        match &self.thir[id].kind {
            ExprKind::Scope { value, .. }
            | ExprKind::Borrow { arg: value, .. }
            | ExprKind::Deref { arg: value } => self.byte_string(*value),
            ExprKind::Literal { lit, .. } => match &lit.node {
                LitKind::ByteStr(bytes, _) => Some(bytes.as_byte_str().to_vec()),
                _ => None,
            },
            _ => None,
        }
    }
}
