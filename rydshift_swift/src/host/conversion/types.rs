//! The Swift type a platform declares for a value of a Rust type that crosses to it.

use super::{callback_signature, held, measure, tuple_parts};
use crate::body::Lowering;
use crate::swift::Type as SwiftType;
use rydshift_ir::host::swift::Conversion;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

impl<'ir> Lowering<'ir, '_> {
    /// The Swift type of what `conversion` makes of a value of the Rust type `ty` for Swift.
    pub(in crate::host) fn platform_type(
        &self,
        conversion: &Conversion,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftType> {
        Some(match conversion {
            Conversion::Same => self.ty(ty.peel_references(), span)?,
            Conversion::Conformer { trait_id } => {
                self.module
                    .content_type(*trait_id, ty.peel_references(), Some(span))?
            }
            Conversion::Char => SwiftType::named("Swift", &["Character"]),
            Conversion::Unit => SwiftType::unit(),
            Conversion::Count => SwiftType::named("Swift", &["Int"]),
            Conversion::Text => SwiftType::named("Swift", &["String"]),
            Conversion::Measure => measure(),
            Conversion::Data => SwiftType::named("Foundation", &["Data"]),
            Conversion::Optional(inner) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![self.platform_type(inner, held(ty)?, span)?],
            },
            Conversion::Sequence(inner) => SwiftType::Named {
                path: vec!["Swift".to_owned(), "Array".to_owned()],
                arguments: vec![self.platform_type(inner, held(ty)?, span)?],
            },
            Conversion::Raw { platform, .. }
            | Conversion::Cases { platform, .. }
            | Conversion::Record { platform, .. } => {
                self.module.framework_type(platform, Some(span))?
            }
            Conversion::Throws(inner) => {
                let value = match ty {
                    Type::Std(StdType::Result, arguments) => arguments.first()?,
                    _ => return None,
                };
                self.platform_type(inner, value, span)?
            }
            Conversion::Future => return self.future_elsewhere(span),
            Conversion::Tuple(parts) if let [part] = parts.as_slice() => {
                self.platform_type(part, tuple_parts(ty)?.first()?, span)?
            }
            Conversion::Tuple(parts) => SwiftType::Tuple(
                parts
                    .iter()
                    .zip(tuple_parts(ty)?)
                    .map(|(part, part_type)| self.platform_type(part, part_type, span))
                    .collect::<Option<_>>()?,
            ),
            Conversion::Built { trait_id } => SwiftType::Function {
                params: Vec::new(),
                throws: None,
                output: Box::new(self.module.content_type(*trait_id, ty, Some(span))?),
            },
            Conversion::Callback {
                arguments, output, ..
            } => {
                let (params, given) = callback_signature(ty)?;
                let mut platform = Vec::new();
                for (conversion, param) in arguments.iter().zip(params) {
                    platform.push(self.platform_type(conversion, param, span)?);
                }
                SwiftType::Function {
                    params: platform,
                    throws: None,
                    output: Box::new(self.platform_type(output, given, span)?),
                }
            }
        })
    }
}
