//! What an iterator's items are gathered into: a collection by its `FromIterator`.

use rydshift_ir::call::{Call, Proof};
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::proc_macro::StreamCollection;
use rydshift_ir::std_sites::IteratorsSite;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::{Type, Tys};

use super::receivers::iterable_item;
use crate::body::Lowering;
use crate::body::locations::std_location;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Literal, Statement};

/// What a gathering stops at: nothing, a `None`, or an `Err`.
#[derive(Clone, Copy)]
pub(in crate::calls) enum Stops {
    Never,
    AtNone,
    AtErr,
}

/// What a collection is built with: the impls its build is handed, and the layout at its site.
#[derive(Clone, Copy)]
pub(in crate::calls) struct BuiltWith<'p> {
    pub(in crate::calls) proofs: &'p [Proof],
    pub(in crate::calls) layouts: Option<LayoutSite>,
}

impl Stops {
    /// What `output` is gathered as, and where it gathers into an `Option` or a `Result`, what
    /// it holds.
    pub(in crate::calls) fn of(output: &Type) -> (Stops, &Type) {
        match output {
            Type::Std(StdType::Option, parts) if let [held] = parts.as_slice() => {
                (Stops::AtNone, held)
            }
            Type::Std(StdType::Result, parts) if let [held, _] = parts.as_slice() => {
                (Stops::AtErr, held)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => (Stops::Never, output),
        }
    }

    /// The runtime's method that gathers into what `name` names, as this stops: `collectVec`,
    /// `collectOptionVec`, `collectResultVec`.
    fn method(self, name: &str) -> String {
        match self {
            Stops::Never => format!("collect{name}"),
            Stops::AtNone => format!("collectOption{name}"),
            Stops::AtErr => format!("collectResult{name}"),
        }
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// `collect` of `iterator`, whose items are those of `iterable`, into `output`, by `built`, a
    /// call of the standard impl of `FromIterator`, whose proof is handed what a collection of
    /// `std::collections` is built with and which names the layout it sorts or grows by.
    pub(crate) fn gathered(
        &self,
        iterator: SwiftExpression,
        output: &Type,
        iterable: &Type,
        built: Option<&Call>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (stops, collection) = Stops::of(output);
        // What an iterator of the program's gives is what its `FromIterator` takes.
        let item = iterable_item(iterable).or_else(|| {
            built
                .and_then(|call| call.proofs.first())
                .and_then(|proof| proof.trait_ref.types().next())
                .cloned()
        });
        // What is gathered is each item, or what each holds where an item may stop it.
        let gathered_item = match stops {
            Stops::Never => item.as_ref(),
            Stops::AtNone | Stops::AtErr => {
                if let Some(Type::Std(StdType::Option | StdType::Result, parts)) = &item {
                    parts.first()
                } else {
                    None
                }
            }
        };
        // A collection of `std::collections` is built with what the impl's proof is handed: the
        // impl of an option's or a result's is handed what builds the collection it holds.
        if let Some(call) = built
            && let Some(proof) = call.proofs.first()
            && CollectionKind::of(collection).is_some()
        {
            return self.gathered_into(
                iterator,
                stops,
                collection,
                gathered_item,
                BuiltWith {
                    proofs: &proof.nested,
                    layouts: call.layouts,
                },
                span,
            );
        }
        // A stream makes room for the hint's lower bound, then takes each item.
        if let (Stops::Never, Some(gathered)) = (stops, gathered_item)
            && let Some(collection) = StreamCollection::of(collection, gathered)
        {
            let name = match collection {
                StreamCollection::Trees => "collectTokenTrees",
                StreamCollection::Streams => "collectTokenStreams",
            };
            return Some(iterator.member(name).call(Vec::new()).tried());
        }
        let layouts = built.and_then(|call| call.layouts);
        if let Some(converted) = self.converted_gathering(
            iterator.clone(),
            stops,
            collection,
            gathered_item,
            layouts,
            span,
        ) {
            return converted;
        }
        let name = match collection {
            Type::Std(StdType::Vec, _) => "Vec",
            Type::Unit => "Unit",
            // Text is made of characters, `&str`s or `String`s.
            Type::Std(StdType::String, _)
                if gathered_item.is_some_and(|part| {
                    matches!(
                        part.peel_references(),
                        Type::Char | Type::Str | Type::Std(StdType::String, _)
                    ) || matches!(part, Type::Std(StdType::Cow | StdType::Box, parts) if parts.first() == Some(&Type::Str))
                }) =>
            {
                // Where the crate reads where text lies, a first `Cow` that borrows is copied.
                if gathered_item.is_some_and(|part| matches!(part, Type::Std(StdType::Cow, _)))
                    && self.module.places_viewed_text()
                {
                    "PlacedString"
                } else {
                    "String"
                }
            }
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                return self.gathered_by_witness(iterator, item.as_ref(), built, span);
            }
        };
        // A vector grows by the layout its `FromIterator` is handed.
        let handed = if name == "Vec" {
            vec![self.vec_growth(layouts, span)?]
        } else {
            Vec::new()
        };
        Some(iterator.member(&stops.method(name)).call(handed).tried())
    }
}

impl Lowering<'_, '_> {
    /// `collect` of `iterator`, of `item`s, by the witness of the `FromIterator` the call `built`
    /// selects, handed the iterator as its own iterable: a tuple of what extends, and an option or
    /// a result of anything gathered.
    fn gathered_by_witness(
        &self,
        iterator: SwiftExpression,
        item: Option<&Type>,
        built: Option<&Call>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (Some(proof), Some(item)) = (built.and_then(|call| call.proofs.first()), item) else {
            self.module.error(
                span,
                "rydshift: an iterator gathered without the `FromIterator` it is gathered by",
            );
            return None;
        };
        let witness = self.module.witness_type(proof, span)?;
        let item = self.ty(item, span)?;
        let stepping = Runtime::IteratingAs.ty(vec![item.clone(), Runtime::Iter.ty(vec![item])]);
        // `collect` calls `from_iter` where an impl that tracks reports.
        let at = std_location(StdPanicSite::Iterators(IteratorsSite::CollectFromIter));
        Some(
            SwiftExpression::TypeName(witness)
                .member("fromIter")
                .call_with(vec![
                    Argument {
                        label: None,
                        value: iterator,
                    },
                    Argument {
                        label: None,
                        value: SwiftExpression::Metatype(Runtime::Iterable.ty(vec![stepping])),
                    },
                    Argument {
                        label: Some("at".to_owned()),
                        value: at,
                    },
                ])
                .tried(),
        )
    }

    /// `collect` of `iterator` into `collection`, a collection of `std::collections`, built as
    /// `made` says, or into an option or a result of one, where an item that is a `None` or an
    /// `Err` stops it, each other's payload, `payload`, gathered.
    pub(in crate::calls) fn gathered_into(
        &self,
        iterator: SwiftExpression,
        stops: Stops,
        collection: &Type,
        payload: Option<&Type>,
        made: BuiltWith<'_>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let BuiltWith { proofs, layouts } = made;
        let method = match stops {
            Stops::Never => {
                return self.gathered_collection(iterator, collection, proofs, layouts, span);
            }
            Stops::AtNone => "collectOption",
            Stops::AtErr => "collectResult",
        };
        // `FromIterator` of an option or a result gathers options or results.
        let Some(payload) = payload else {
            self.module.error(
                span,
                "rydshift: an option or a result gathered of items that are neither",
            );
            return None;
        };
        let payloads = "payloads";
        let collected = self.gathered_collection(
            SwiftExpression::name(payloads),
            collection,
            proofs,
            layouts,
            span,
        )?;
        let gather = SwiftExpression::Closure {
            params: vec![(
                payloads.to_owned(),
                Runtime::Iter.ty(vec![self.ty(payload, span)?]),
            )],
            throws: Some(panics()),
            output: self.ty(collection, span)?,
            body: vec![Statement::Return(Some(collected))],
        };
        let abandon = self
            .glue_drop(collection, span)?
            .unwrap_or(SwiftExpression::Literal(Literal::Nil));
        Some(iterator.member(method).call(vec![gather, abandon]).tried())
    }
}

/// What a boxed or shared slice, boxed text or a `Cow` of text is gathered as: the vector of its
/// elements or the string of its text, made one as its `FromIterator` makes it.
enum Converted<'t> {
    /// A box or an `Rc` of elements of this type, whose capacity nothing reads.
    Slice(&'t Type),
    /// The owned text of a `Cow`.
    OwnedText,
    /// The text of a box.
    BoxedText,
    /// The vector of elements of this type a `Cow` owns, which grows by the layout it is handed.
    OwnedSlice(&'t Type),
}

impl Lowering<'_, '_> {
    /// `collect` of `iterator` into `collection`, a boxed or shared slice or a `Cow` of text,
    /// where it is one: `None` where it is none of them.
    fn converted_gathering(
        &self,
        iterator: SwiftExpression,
        stops: Stops,
        collection: &Type,
        gathered_item: Option<&Type>,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<Option<SwiftExpression>> {
        let text_item = gathered_item.is_some_and(|part| {
            matches!(
                part.peel_references(),
                Type::Char | Type::Str | Type::Std(StdType::String, _)
            )
        });
        let converted = if let Type::Std(StdType::Box | StdType::Rc, parts) = collection
            && let Some(Type::Slice(element)) = parts.first()
        {
            Converted::Slice(element)
        } else if let Type::Std(StdType::Cow, parts) = collection
            && matches!(parts.first(), Some(Type::Str))
            && text_item
        {
            Converted::OwnedText
        } else if let Type::Std(StdType::Box, parts) = collection
            && matches!(parts.first(), Some(Type::Str))
            && text_item
        {
            Converted::BoxedText
        } else if let Type::Std(StdType::Cow, parts) = collection
            && let Some(Type::Slice(element)) = parts.first()
        {
            Converted::OwnedSlice(element)
        } else {
            return None;
        };
        Some(self.converted_collected(iterator, stops, collection, converted, layouts, span))
    }

    fn converted_collected(
        &self,
        iterator: SwiftExpression,
        stops: Stops,
        collection: &Type,
        converted: Converted<'_>,
        layouts: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let made = self.ty(collection, span)?;
        let (base, handed, gathered) = match converted {
            Converted::Slice(element) => (
                "Vec",
                vec![
                    SwiftExpression::TypeName(Runtime::VecGrowth.ty(Vec::new())).member("unknown"),
                ],
                self.ty(
                    &Type::Std(StdType::Vec, Tys::new(vec![element.clone()])),
                    span,
                )?,
            ),
            Converted::OwnedSlice(element) => (
                "Vec",
                vec![self.vec_growth(layouts, span)?],
                self.ty(
                    &Type::Std(StdType::Vec, Tys::new(vec![element.clone()])),
                    span,
                )?,
            ),
            Converted::OwnedText | Converted::BoxedText => (
                "String",
                Vec::new(),
                self.ty(&Type::Std(StdType::String, Tys::new(Vec::new())), span)?,
            ),
        };
        let wrap = |value: SwiftExpression| match converted {
            Converted::Slice(_) => {
                SwiftExpression::TypeName(made.clone()).call(vec![SwiftExpression::Whole(
                    Box::new(value.member("elements")),
                )])
            }
            Converted::OwnedText | Converted::OwnedSlice(_) => {
                SwiftExpression::TypeName(made.clone())
                    .member("Owned")
                    .call(vec![value])
            }
            Converted::BoxedText => {
                SwiftExpression::TypeName(made.clone()).call(vec![value.member("str")])
            }
        };
        let collected = iterator.member(&stops.method(base)).call(handed).tried();
        let name = "gathered";
        let mapping = || SwiftExpression::Closure {
            params: vec![(name.to_owned(), gathered.clone())],
            throws: None,
            output: made.clone(),
            body: vec![Statement::Return(Some(wrap(SwiftExpression::name(name))))],
        };
        Some(match stops {
            Stops::Never => wrap(collected),
            Stops::AtNone => collected.member("map").call(vec![mapping()]),
            Stops::AtErr => collected.member("map").call(vec![mapping()]).tried(),
        })
    }
}
