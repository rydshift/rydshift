//! A call whose answer is a mutable reference into what it lent the island to change: each
//! parameter's places lent to change are kept, in the order the island holds them, and the
//! answer is read as where it refers among them (`island/IslandLentPlaces.swift`).

use rydshift_ir::item::Lending;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::FreshNames;
use super::layouts::kind;
use crate::SwiftCodegen;
use crate::island::wire::codecs;
use crate::runtime::island::{Codec, IslandMember};
use crate::runtime::{IslandType, Runtime};
use crate::swift::{Argument, Cast, Expression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

impl SwiftCodegen<'_> {
    /// The statements that keep the places the parameter `name` of type `ty` lent to change once
    /// it is written by `writer`, under the name they bind them to: a mutable reference the
    /// function keeps lends what it refers to last, after what is inside it.
    pub(super) fn kept_places(
        &self,
        writer: &str,
        (ty, name, lending): (&Type, &str, Lending),
        names: &mut impl FreshNames,
        span: SpanId,
    ) -> Option<(Vec<Statement>, String)> {
        let mut kept = Vec::new();
        if let Type::Reference {
            mutable: true,
            pointee,
        } = ty
            && lending == Lending::Kept
            && !self.stays_in_island(pointee)
            && !matches!(**pointee, Type::Std(StdType::Formatter, _))
        {
            let value = Expression::name(name);
            let arguments = match &**pointee {
                Type::Slice(element) => vec![
                    Argument {
                        label: Some("slice".to_owned()),
                        value,
                    },
                    Argument {
                        label: None,
                        value: self.island_codec(element, span)?,
                    },
                ],
                _ if mutable_reference_is_object(pointee) => {
                    let swift = self.swift_type(pointee, Some(span))?;
                    let replace = Expression::Closure {
                        params: vec![
                            ("lent".to_owned(), swift.clone()),
                            ("left".to_owned(), swift),
                        ],
                        throws: None,
                        output: SwiftType::unit(),
                        body: vec![Statement::Assign {
                            target: Expression::name("_"),
                            value: Expression::name("lent")
                                .member("replace")
                                .call_labelled("with", Expression::name("left")),
                        }],
                    };
                    vec![
                        Argument {
                            label: Some("object".to_owned()),
                            value,
                        },
                        Argument {
                            label: None,
                            value: self.island_codec(pointee, span)?,
                        },
                        Argument {
                            label: None,
                            value: replace,
                        },
                    ]
                }
                _ => vec![
                    Argument { label: None, value },
                    Argument {
                        label: None,
                        value: self.island_codec(pointee, span)?,
                    },
                ],
            };
            kept.push(Statement::Expression(
                Expression::name(writer)
                    .member(IslandMember::Lent.as_str())
                    .call_with(arguments),
            ));
        }
        let places = names.fresh("lent");
        kept.push(Statement::Let {
            name: places.clone(),
            ty: None,
            value: Some(
                Expression::name(writer)
                    .member(IslandMember::Lent.as_str())
                    .call(Vec::new()),
            ),
        });
        Some((kept, places))
    }

    /// The codec of a shared reference to `pointee` by `borrowed`, that of what it refers to: an
    /// answer that says where its references refer does so of each one to a sized value, whether
    /// or not the program holds it where it lies.
    pub(crate) fn referring_codec(&self, borrowed: Expression, pointee: &Type) -> Expression {
        match pointee {
            // Each says where it lies itself.
            Type::Str | Type::Slice(_) | Type::TraitObject(_) => borrowed,
            _ if mutable_reference_is_object(pointee) => {
                codecs(Codec::Referred).call(vec![borrowed, kind(pointee)])
            }
            _ => codecs(Codec::Passed).call(vec![borrowed]),
        }
    }

    /// The codec of the answer that is a mutable reference to `pointee`, found in the places the
    /// call's parameters lent to change, where those are being read.
    pub(crate) fn placed_codec(&self, pointee: &Type, span: SpanId) -> Option<Expression> {
        let lent = self.answer_lent.borrow().clone()?;
        let placed = codecs(Codec::Placed);
        let label = match pointee {
            Type::Slice(_) => Some("slice"),
            Type::Str => Some("text"),
            _ if mutable_reference_is_object(pointee) => Some("object"),
            _ => None,
        };
        let codec = placed.call_with(vec![Argument {
            label: label.map(str::to_owned),
            value: Expression::name(&lent),
        }]);
        // Typed, as nothing else says what the codec gives.
        let referred = self.swift_type(
            &Type::Reference {
                mutable: true,
                pointee: Ty::new(pointee.clone()),
            },
            Some(span),
        )?;
        Some(Expression::Cast {
            value: Box::new(codec),
            ty: Runtime::Island(IslandType::Codec).ty(vec![referred]),
            cast: Cast::Up,
        })
    }
}
