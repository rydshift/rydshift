//! `map` of an array whose elements, or what it maps them to, have glue.

use rydshift_ir::expression::Expression;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::calls::iterators::owning::Called;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};

/// The element type of the array `arguments` hand `map`, and that of the array it gives.
fn mapped_elements<'ty>(
    arguments: &'ty [Expression],
    output: &'ty Type,
) -> Option<(&'ty Type, &'ty Type)> {
    let (
        Some(Type::Array { element, .. }),
        Type::Array {
            element: mapped, ..
        },
    ) = (arguments.first().map(|array| &array.ty), output)
    else {
        return None;
    };
    Some((element, mapped))
}

impl<'ir> Lowering<'ir, '_> {
    /// Whether `map` of the array `arguments` hand, giving `output`, drops what it holds or
    /// makes as a panic unwinds through it: its elements or what it maps them to have glue.
    pub(super) fn array_map_drops(
        &self,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
    ) -> Option<bool> {
        let Some((element, mapped)) = mapped_elements(arguments, output) else {
            self.module
                .error(span, "rydshift: an array's `map` of no array, or to none");
            return None;
        };
        Some(self.module.has_glue(element, span)? || self.module.has_glue(mapped, span)?)
    }

    /// `map` of that array by the runtime's, handed the glue of the elements and of what they
    /// map to, which it drops as Rust's does.
    pub(super) fn dropping_array_map(
        &mut self,
        arguments: &'ir [Expression],
        output: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (element, mapped) = mapped_elements(arguments, output)?;
        let input_drops = self.module.has_glue(element, span)?;
        let output_drops = self.module.has_glue(mapped, span)?;
        let mut values = self.operands(arguments.iter(), out)?;
        let owned =
            self.owned_closures(&mut values, arguments, None, Called::ByReference, span, out)?;
        if input_drops {
            values.push(self.module.dropping_closure(element, span)?);
        } else if output_drops {
            values.push(SwiftExpression::Literal(Literal::Nil));
        }
        if output_drops {
            values.push(self.module.dropping_closure(mapped, span)?);
        }
        let made = SwiftExpression::TypeName(Runtime::Arrays.ty(vec![self.ty(element, span)?]))
            .member("map")
            .call(values)
            .tried();
        if owned.is_empty() {
            return Some(made);
        }
        self.dropping_after_made(made, owned, output, span)
    }
}
