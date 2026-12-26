//! What a leaked box gives: the mutable borrow of what it held, for good.

use rydshift_ir::expression::Expression;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::places::AddressedKind;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};
use crate::types::{Addressing, mutable_reference_is_object};

impl<'ir> Lowering<'ir, '_> {
    /// `Box::leak` of `value`, the box `arguments` holds: the box, which nothing else names, is
    /// the place borrowed.
    pub(super) fn leaked_box(
        &mut self,
        value: SwiftExpression,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let held = match arguments.first().map(|argument| &argument.ty) {
            Some(Type::Std(StdType::Box, held)) => held.first(),
            Some(_) | None => None,
        };
        Some(match held {
            // A box of a function is its `Owning`, which the borrow reaches in a place that
            // holds it, nothing else naming it.
            Some(held) if self.module.callable_signature(held).is_some() => {
                let leaked = self.fresh("leaked");
                out.push(Statement::Var {
                    name: leaked.clone(),
                    ty: None,
                    value: Some(value),
                });
                self.place_reference(SwiftExpression::Name(leaked), held, span)?
            }
            Some(held) if mutable_reference_is_object(held) => value.member("value"),
            Some(Type::Slice(_)) => Runtime::MutSlice.value().call_labelled("boxed", value),
            Some(held) => {
                let leaked = self.fresh("leaked");
                out.push(Statement::Let {
                    name: leaked.clone(),
                    ty: None,
                    value: Some(value),
                });
                let reference = self.place_reference(
                    SwiftExpression::Name(leaked.clone()).member("value"),
                    held,
                    span,
                )?;
                // Where the crate reads where the value lies, it lies in the box, which
                // `Box::from_raw` takes back from the pointer of the reference.
                if self.module.addressed_pointee(held) {
                    reference.member("placed").call_labelled(
                        "at",
                        Runtime::RawPointers
                            .value()
                            .member("placeAddress")
                            .call_labelled("ofBox", SwiftExpression::Name(leaked)),
                    )
                } else {
                    if self.module.pointer_addressing(held) == Some(Addressing::Valued) {
                        self.unplaced(held, span);
                    }
                    reference
                }
            }
            None => {
                self.module
                    .error(span, "rydshift: Box::leak of what is no box");
                return None;
            }
        })
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `boxed`, the box `Box::new` makes of `held`, at the alignment of a zero-sized value, as
    /// Rust's box of one lies, in a crate that reads the address of a box. Generic code is handed
    /// no layout of what it boxes, and is refused where the crate reads such an address.
    pub(super) fn dangling_box(
        &mut self,
        boxed: SwiftExpression,
        held: Option<&'ir Expression>,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let context = self.module.context;
        let reads = context.addressed.own().holds_any(AddressedKind::Box);
        let Some(held) = held else {
            return Some(boxed);
        };
        if !reads {
            return Some(boxed);
        }
        let Some(layout) = layouts.and_then(|site| context.krate.known_layout(site)) else {
            // Generic code is handed the layout of what it boxes, which says at run time whether
            // the value is zero-sized.
            if let Some(site) = layouts {
                let kind = self.module.handed_layout_kind(site, span)?;
                return Some(
                    Runtime::RawPointers
                        .value()
                        .member("dangling")
                        .call_with(vec![
                            Argument::unlabelled(boxed),
                            Argument {
                                label: Some("layout".to_owned()),
                                value: SwiftExpression::TypeName(kind).member("rust"),
                            },
                        ]),
                );
            }
            self.module
                .context
                .addresses
                .borrow_mut()
                .unplaced(Type::Std(StdType::Box, vec![held.ty.clone()].into()), span);
            return Some(boxed);
        };
        if layout.memory.size != 0 {
            return Some(boxed);
        }
        Some(Runtime::RawPointers.value().member("dangling").call(vec![
            boxed,
            SwiftExpression::Literal(Literal::Integer {
                magnitude: u128::from(layout.memory.align),
                negative: false,
            }),
        ]))
    }
}
