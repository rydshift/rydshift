//! Indexing: the element of an array, a vector or a slice at a position, checked to be in
//! bounds as Rust's indexing is, the slice of one at a range (`ranges.rs`), and the value of a
//! deque's position or of a map's key.

mod collections;
mod generic;
mod objects;
mod ranges;

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::{CStrType, c_str_type};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::slice::generic_index;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::translation::Bounds;
use rydshift_ir::types::Type;

use self::generic::GenericAccess;
use self::ranges::{Lent, Range};
use crate::body::Lowering;
use crate::body::references::mut_ref;
use crate::runtime::{CText, Runtime};
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

/// What an index is lowered for: a value read, or a place written. An array is a Swift value,
/// so a write indexes its place where a read may index a copy.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    Read,
    Write,
}

/// What an array, a vector or a slice holds its elements in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Indexed {
    Array,
    Vector,
    Slice,
}

impl Indexed {
    fn of(ty: &Type) -> Option<(Indexed, &Type)> {
        match ty.peel_references() {
            Type::Array { element, .. } => Some((Indexed::Array, element)),
            Type::Std(StdType::Vec, arguments) => {
                arguments.first().map(|element| (Indexed::Vector, element))
            }
            Type::Slice(element) => Some((Indexed::Slice, element)),
            Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Host(_) => None,
        }
    }

    /// The elements of `value` as a slice.
    fn slice(self, value: SwiftExpression) -> SwiftExpression {
        match self {
            Indexed::Array => SwiftExpression::Whole(Box::new(value)),
            Indexed::Vector => SwiftExpression::Whole(Box::new(value.member("elements"))),
            Indexed::Slice => value,
        }
    }
}

/// How text is sliced at a range: `index`, which panics where the range does not slice it, or
/// `get`, which gives none.
#[derive(Clone, Copy)]
pub(crate) enum TextSlice {
    Index,
    Get,
}

/// The runtime's `get` of text at the range its `index` is `member`: `getRange` of `range`.
fn got(member: &str) -> String {
    let mut name = "get".to_owned();
    let mut characters = member.chars();
    if let Some(first) = characters.next() {
        name.extend(first.to_uppercase());
        name.push_str(characters.as_str());
    }
    name
}

/// Where an indexing reads: what it indexes, by what, and the location it hands what may panic.
#[derive(Clone, Copy)]
pub(crate) struct IndexSite<'ir> {
    pub(crate) base: &'ir Expression,
    pub(crate) index: &'ir Expression,
    pub(crate) caller: Option<CallerLocation>,
}

impl<'ir> Lowering<'ir, '_> {
    /// `get` of a slice by a range: the slice at it, or none where indexing by it panics.
    pub(crate) fn slice_got(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.sliced(base, index, Lent::Got, None, span, out)
    }

    /// `get_mut` of a slice by a range: the mutable slice at it, or none where indexing panics.
    pub(crate) fn slice_got_mut(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        self.sliced(base, index, Lent::GotMutable, None, span, out)
    }

    /// The element of `base` at `index`, or the slice of it at `index`, a range.
    pub(crate) fn indexed(
        &mut self,
        site: IndexSite<'ir>,
        access: Access,
        proof: Option<&'ir Proof>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let IndexSite {
            base,
            index,
            caller,
        } = site;
        // A trait object of `Index` indexes itself, by the impl its vtable holds.
        if access == Access::Read
            && let Some(proof) = proof
            && matches!(proof.source, ProofSource::Vtable { .. })
        {
            return self.object_indexed(site, access, proof, span, out);
        }
        if generic_index(&index.ty) {
            let access = match access {
                Access::Read => GenericAccess::Read,
                Access::Write => GenericAccess::Write,
            };
            return self.generic_indexed(site, access, proof, span, out);
        }
        let location = match caller {
            Some(caller) => Some(self.caller_location(caller, span)?),
            None => None,
        };
        if let Type::Str | Type::Std(StdType::String, _) = base.ty.peel_references() {
            return self.text_sliced(base, index, TextSlice::Index, location, span, out);
        }
        if let Some(kind) = CollectionKind::of(&base.ty) {
            return self.collection_index(kind, site, location, proof, span, out);
        }
        // A `CString` indexed by `..` is the bytes of the `CStr` it owns, and a `CStr` indexed
        // from a position the C string from there, which panics where it is indexed, as
        // `Index::index` tracks its caller.
        match c_str_type(&base.ty) {
            Some(CStrType::CString) => return self.value(base, out),
            Some(CStrType::CStr) => {
                let Some(location) = location else {
                    self.module.error(
                        span,
                        "rydshift: a checked index without its caller location",
                    );
                    return None;
                };
                let text = self.value(base, out)?;
                let range = self.value(index, out)?;
                return Some(
                    CText::CStrs
                        .value()
                        .member("index")
                        .call_with(vec![
                            Argument::unlabelled(text),
                            Argument::unlabelled(range),
                            Argument {
                                label: Some("at".to_owned()),
                                value: location,
                            },
                        ])
                        .tried(),
                );
            }
            Some(
                CStrType::NulError
                | CStrType::FromVecWithNulError
                | CStrType::IntoStringError
                | CStrType::FromBytesWithNulError
                | CStrType::FromBytesUntilNulError
                | CStrType::Display,
            )
            | None => {}
        }
        if !matches!(index.ty.peel_references(), Type::Int(_)) {
            return self.sliced(base, index, Lent::Shared, location, span, out);
        }
        // What an index reaches past a deref is an array, a vector or a slice, or text or a
        // collection, which return above.
        let Some((indexed, element)) = Indexed::of(&base.ty) else {
            self.module.error(
                span,
                "rydshift: an index of what is no array, vector or slice",
            );
            return None;
        };
        // The place of an array or a mutable slice written, which evaluates nothing but what
        // refers to it, is itself; anything else is held, as the base is read again for its count.
        let (base, position) = match (access, indexed) {
            (Access::Write, Indexed::Array | Indexed::Slice) => {
                let place = self.place(base, out)?;
                (place, self.value(index, out)?)
            }
            (Access::Read, Indexed::Array | Indexed::Vector | Indexed::Slice)
            | (Access::Write, Indexed::Vector) => {
                let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
                let (Some(base), Some(position)) = (values.next(), values.next()) else {
                    self.module.error(
                        span,
                        "rydshift: an index with other than a base and a position",
                    );
                    return None;
                };
                (self.spill(base, out), position)
            }
        };
        if access == Access::Read && indexed == Indexed::Slice {
            if self.unchecked() {
                let start = base.clone().member("startIndex");
                return Some(SwiftExpression::Subscript {
                    base: Box::new(base),
                    index: Box::new(SwiftExpression::Binary {
                        operator: "+",
                        lhs: Box::new(start),
                        rhs: Box::new(int(position)),
                    }),
                });
            }
            let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
            let Some(location) = location else {
                self.module.error(
                    span,
                    "rydshift: a checked index without its caller location",
                );
                return None;
            };
            return Some(
                SwiftExpression::TypeName(slices)
                    .member("element")
                    .call_with(vec![
                        Argument::unlabelled(base),
                        Argument::unlabelled(position),
                        Argument {
                            label: Some("at".to_owned()),
                            value: location,
                        },
                    ])
                    .tried(),
            );
        }
        // A mutable slice, the runtime's `MutSlice`, counts its positions from zero.
        let elements = match indexed {
            Indexed::Vector => base.member("elements"),
            Indexed::Array | Indexed::Slice => base,
        };
        self.element_at(elements, position, location, span, out)
    }

    /// The place of the element of `elements`, a Swift array or a `MutSlice`, at `position`,
    /// checked to be in bounds unless the item's bounds are unchecked.
    fn element_at(
        &mut self,
        elements: SwiftExpression,
        position: SwiftExpression,
        location: Option<SwiftExpression>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let checked = if self.unchecked() {
            int(position)
        } else {
            let Some(location) = location else {
                self.module.error(
                    span,
                    "rydshift: a checked index without its caller location",
                );
                return None;
            };
            Runtime::Bounds
                .value()
                .member("checked")
                .call_with(vec![
                    Argument::unlabelled(position),
                    Argument::unlabelled(elements.clone().member("count")),
                    Argument {
                        label: Some("at".to_owned()),
                        value: location,
                    },
                ])
                .tried()
        };
        let position = self.spill(checked, out);
        Some(SwiftExpression::Subscript {
            base: Box::new(elements),
            index: Box::new(position),
        })
    }

    /// Whether the item is translated on the author's word that every index is in bounds.
    fn unchecked(&self) -> bool {
        self.module.decided(self.item).bounds == Bounds::Unchecked
    }

    /// The text of `base`, a `str` or a `String`, at the range `index`, sliced at char boundaries
    /// as Rust's `SliceIndex<str>` is: by its `index`, which panics, or its `get`.
    pub(crate) fn text_sliced(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        slice: TextSlice,
        location: Option<SwiftExpression>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // Text is indexed by the ranges of `usize` and pairs of bounds, which a `SliceIndex` the
        // driver models none of could add to.
        let Some(range) = Range::of(index) else {
            self.module.error(
                span,
                "rydshift: an index of text by what is no range of positions",
            );
            return None;
        };
        let owned = matches!(base.ty.peel_references(), Type::Std(StdType::String, _));
        let of_text = |text: SwiftExpression| {
            if owned { text.member("str") } else { text }
        };
        // `..` is the whole text.
        let Some((member, bounds)) = range.member() else {
            let text = of_text(self.whole(base, &range, span, out)?);
            return Some(match slice {
                TextSlice::Index => text,
                TextSlice::Get => {
                    SwiftExpression::TypeName(SwiftType::named("Swift", &["Optional"]))
                        .member("some")
                        .call(vec![text])
                }
            });
        };
        let mut values = self
            .operands(std::iter::once(base).chain(bounds), out)?
            .into_iter();
        let Some(text) = values.next() else {
            self.module.error(span, "rydshift: an index with no base");
            return None;
        };
        let Some(arguments) = self.range_arguments(&range, values, out) else {
            self.module
                .error(span, "rydshift: an end of a range without its value");
            return None;
        };
        let text = of_text(text);
        Some(match slice {
            TextSlice::Index => {
                let Some(location) = location else {
                    self.module.error(
                        span,
                        "rydshift: a checked index without its caller location",
                    );
                    return None;
                };
                let mut labelled: Vec<_> =
                    arguments.into_iter().map(Argument::unlabelled).collect();
                labelled.push(Argument {
                    label: Some("at".to_owned()),
                    value: location,
                });
                text.member(member).call_with(labelled).tried()
            }
            TextSlice::Get => text.member(&got(member)).call(arguments),
        })
    }

    /// `IndexMut::index_mut(base, index)`, `base` a `&mut` of what is indexed: a `&mut` of the
    /// element at a position, which is the element where it is an object of the runtime's, or
    /// the `MutSlice` of the elements at a range.
    pub(crate) fn index_mut(
        &mut self,
        base: &'ir Expression,
        index: &'ir Expression,
        caller: Option<CallerLocation>,
        proof: Option<&'ir Proof>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if generic_index(&index.ty) {
            return self.generic_indexed(
                IndexSite {
                    base,
                    index,
                    caller,
                },
                GenericAccess::Lent,
                proof,
                span,
                out,
            );
        }
        let location = match caller {
            Some(caller) => Some(self.caller_location(caller, span)?),
            None => None,
        };
        if !matches!(index.ty.peel_references(), Type::Int(_)) {
            return self.sliced(base, index, Lent::Mutable, location, span, out);
        }
        if let Some(CollectionKind::VecDeque) = CollectionKind::of(&base.ty) {
            let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
            let (Some(deque), Some(position)) = (values.next(), values.next()) else {
                self.module.error(
                    span,
                    "rydshift: an index with other than a base and a position",
                );
                return None;
            };
            let Some(location) = location else {
                self.module.error(
                    span,
                    "rydshift: a checked index without its caller location",
                );
                return None;
            };
            let place = deque
                .member("indexMut")
                .call_with(vec![
                    Argument::unlabelled(position),
                    Argument {
                        label: Some("at".to_owned()),
                        value: location,
                    },
                ])
                .tried();
            let objects = matches!(
                base.ty.peel_references(),
                Type::Std(_, parts) if parts.first().is_some_and(mutable_reference_is_object)
            );
            return Some(if objects {
                place.member("value")
            } else {
                place
            });
        }
        let Some((indexed, element)) = Indexed::of(&base.ty) else {
            return self
                .module
                .unsupported(Some(span), "a mutable index of this type");
        };
        let mut values = self.operands([base, index].into_iter(), out)?.into_iter();
        let (Some(lent), Some(position)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: an index with other than a base and a position",
            );
            return None;
        };
        let lent = self.spill(lent, out);
        // A `&mut` of an array is the `MutRef` of its place, of a vector the vector, and of a
        // slice its `MutSlice`, which counts its positions from zero.
        let elements = match indexed {
            Indexed::Array => lent.member("value"),
            Indexed::Vector => lent.member("elements"),
            Indexed::Slice => lent,
        };
        let place = self.element_at(elements, position, location, span, out)?;
        // A `&mut` of an object of the runtime's is the object.
        if mutable_reference_is_object(element) {
            return Some(place);
        }
        let element_type = self.ty(element, span)?;
        let written = self.fresh("written");
        Some(mut_ref(place, element_type, written))
    }
}

/// `position`, a `usize`, as a Swift `Int`.
fn int(position: SwiftExpression) -> SwiftExpression {
    SwiftExpression::TypeName(SwiftType::named("Swift", &["Int"])).call(vec![position])
}
