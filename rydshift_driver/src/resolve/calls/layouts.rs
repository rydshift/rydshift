//! The layouts a standard function reads. Rust's sorts choose their small sorts and partitions
//! by the size of the type they sort and by whether it is `Copy` and `Freeze`, so the order they
//! compare in, and where an unstable sort leaves equal elements, follow it.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind, TypeVisitableExt};
use rustc_span::Span;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::collection_method::CollectionOperation;
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::layout::LayoutFunction;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::vec::VecFunction;

use crate::resolve::body::BodyResolver;
use crate::resolve::layouts::DemandKind;
use crate::resolve::paths::std_path;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What `item`, called at `generic_args`, reads the layouts of, when it reads any.
    /// The site of a call of a standard method the runtime calls an impl's own of, where it is
    /// one: what it hands the impls' own of the codecs they need.
    pub(super) fn requirement_site(
        &self,
        method: rustc_hir::def_id::DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        crate::resolve::layouts::codecs::hands_codecs(&crate::resolve::paths::std_key(tcx, method))
            .then(|| {
                self.resolver.layout_site(
                    self.owner,
                    span,
                    crate::resolve::layouts::DemandKind::Requirement {
                        method,
                        arguments: generic_args,
                    },
                )
            })
    }

    pub(super) fn std_layouts(
        &self,
        item: StdItem,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<LayoutSite> {
        let tcx = self.resolver.tcx;
        if let Some(elements) = self.vector_elements(item, generic_args) {
            return Some(
                self.resolver
                    .growth_layouts_site(self.owner, span, elements),
            );
        }
        // The elements of a slice lie in a row of their size, and those of a vector that
        // allocated none at their alignment: generic code is handed its element's layout.
        if matches!(item, StdItem::Mem(MemFunction::ElementsPointer)) {
            return generic_args.types().next().map(|ty| {
                self.resolver
                    .layout_site(self.owner, span, DemandKind::Standard(vec![ty]))
            });
        }
        // A box of a zero-sized value lies at its alignment. Generic code is handed no layout,
        // and a back end refuses its boxes where the crate reads their addresses.
        if matches!(
            item,
            StdItem::Vec(VecFunction::BoxNew) | StdItem::Future(FutureFunction::BoxPin)
        ) {
            return generic_args
                .types()
                .next()
                .filter(|ty| !ty.has_param())
                .map(|ty| {
                    self.resolver
                        .layout_site(self.owner, span, DemandKind::Standard(vec![ty]))
                });
        }
        // A pointer to a slice has the address of its first element, which lies at its index
        // times its element's size into the elements' array: each slice's element, in order. A
        // pointer erased of its type keeps that address.
        if matches!(
            item,
            StdItem::Mem(
                MemFunction::PointerAddress
                    | MemFunction::PointerAddressEq
                    | MemFunction::PointerEq
                    | MemFunction::PointerCast
            )
        ) {
            let elements: Vec<Ty<'tcx>> = generic_args
                .types()
                .filter_map(|ty| match ty.kind() {
                    TyKind::Slice(element) => Some(*element),
                    _ => None,
                })
                .collect();
            return (!elements.is_empty()).then(|| {
                self.resolver
                    .layout_site(self.owner, span, DemandKind::Standard(elements))
            });
        }
        if item == StdItem::Mem(MemFunction::Discriminant) {
            return generic_args
                .types()
                .next()
                .map(|ty| self.resolver.identity_site(self.owner, span, ty));
        }
        if matches!(
            item,
            StdItem::Layout(
                LayoutFunction::SizeOf
                    | LayoutFunction::SizeOfVal
                    | LayoutFunction::AlignOf
                    | LayoutFunction::AlignOfVal
                    | LayoutFunction::OffsetOf
                    | LayoutFunction::NeedsDrop
                    | LayoutFunction::New
                    | LayoutFunction::Array
                    | LayoutFunction::TypeName
                    | LayoutFunction::TypeNameOfVal
                    | LayoutFunction::ForValue
            )
        ) {
            // A slice's or text's size is its length times its element's, whose layout is
            // handed in its place. Operating-system text, a path and a C string end in bytes.
            let unsized_element = |ty: Ty<'tcx>| match ty.kind() {
                TyKind::Slice(element) => *element,
                TyKind::Str => tcx.types.u8,
                TyKind::Adt(adt, _) if BYTE_TEXTS.contains(&std_path(tcx, adt.did()).as_str()) => {
                    tcx.types.u8
                }
                _ => ty,
            };
            return generic_args.types().next().map(|ty| {
                let laid = if matches!(
                    item,
                    StdItem::Layout(
                        LayoutFunction::SizeOfVal
                            | LayoutFunction::AlignOfVal
                            | LayoutFunction::ForValue
                    )
                ) {
                    unsized_element(ty)
                } else {
                    ty
                };
                self.resolver
                    .layout_site(self.owner, span, DemandKind::Standard(vec![laid]))
            });
        }
        // A hash map or a set made empty reads the size of its entries, to grow as Rust's does.
        if let StdItem::CollectionMethod(call) = item
            && matches!(
                call.operation,
                CollectionOperation::New
                    | CollectionOperation::WithCapacity
                    | CollectionOperation::WithHasher
                    | CollectionOperation::WithCapacityAndHasher
            )
        {
            let mut parts = generic_args.types();
            let entry = match call.kind {
                CollectionKind::HashMap => {
                    let (key, value) = parts.next().zip(parts.next())?;
                    Ty::new_tup(tcx, &[key, value])
                }
                CollectionKind::HashSet => parts.next()?,
                CollectionKind::BTreeMap
                | CollectionKind::BTreeSet
                | CollectionKind::VecDeque
                | CollectionKind::BinaryHeap
                | CollectionKind::LinkedList => return None,
            };
            return Some(self.resolver.growth_layout_site(self.owner, span, entry));
        }
        let sorted = match item {
            StdItem::Slice(
                SliceFunction::Sort
                | SliceFunction::SortBy
                | SliceFunction::SortByKey
                | SliceFunction::SortUnstable
                | SliceFunction::SortUnstableBy
                | SliceFunction::SortUnstableByKey
                | SliceFunction::SelectNthUnstable
                | SliceFunction::SelectNthUnstableBy
                | SliceFunction::SelectNthUnstableByKey,
            ) => vec![generic_args.types().next()?],
            // The pairs of a key and its position: with a `u32` position where that makes them
            // smaller than a `usize` one, which the sort reads both layouts to tell.
            StdItem::Slice(SliceFunction::SortByCachedKey) => {
                let key = generic_args.types().nth(1)?;
                let pair = |index: Ty<'tcx>| Ty::new_tup(tcx, &[key, index]);
                vec![pair(tcx.types.u32), pair(tcx.types.usize)]
            }
            StdItem::Slice(_)
            | StdItem::SliceRuns(_)
            | StdItem::Once(_)
            | StdItem::SyncOnce(_)
            | StdItem::Cell(_)
            | StdItem::Any(_)
            | StdItem::Char(_)
            | StdItem::Clone(_)
            | StdItem::Cmp(_)
            | StdItem::Collection(_)
            | StdItem::CollectionMethod(_)
            | StdItem::Duration(_)
            | StdItem::Fmt(_)
            | StdItem::Future(_)
            | StdItem::Hint(_)
            | StdItem::Iter(_)
            | StdItem::Io(_)
            | StdItem::Library(_)
            | StdItem::Layout(_)
            | StdItem::Mem(_)
            | StdItem::Net(_)
            | StdItem::Path(_)
            | StdItem::CStr(_)
            | StdItem::Env(_)
            | StdItem::Fs(_)
            | StdItem::Process(_)
            | StdItem::ProcMacro(_)
            | StdItem::Num(_)
            | StdItem::Ops(_)
            | StdItem::OptionResult(_)
            | StdItem::Panic(_)
            | StdItem::Range(_)
            | StdItem::String(_)
            | StdItem::Vec(_)
            | StdItem::Thread(_)
            | StdItem::Sync(_)
            | StdItem::Atomic(_)
            | StdItem::Unwind(_) => return None,
        };
        Some(
            self.resolver
                .layout_site(self.owner, span, DemandKind::Standard(sorted)),
        )
    }

    /// The elements of each vector `item`, called at `generic_args`, makes, whose layout it grows
    /// by: a vector, a deque or a heap made empty or with room, room reserved in a vector, of
    /// clones, of a slice's parts or repeats, or of what an iterator splits.
    fn vector_elements(
        &self,
        item: StdItem,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<Vec<Ty<'tcx>>> {
        let mut types = generic_args.types();
        // The element a slice of `&T` or `&[T]` separates or concatenates parts by, where the
        // parts are of elements and not of text.
        let element_of = |part: Ty<'tcx>| match part.peel_refs().kind() {
            TyKind::Str => None,
            TyKind::Slice(element) => Some(*element),
            _ => Some(part.peel_refs()),
        };
        if matches!(
            item,
            StdItem::Vec(
                VecFunction::New
                    | VecFunction::WithCapacity
                    | VecFunction::Reserve
                    | VecFunction::ReserveExact
                    | VecFunction::TryReserve
                    | VecFunction::TryReserveExact
                    | VecFunction::FromElem
                    | VecFunction::ToVec
                    | VecFunction::IntoVec
                    | VecFunction::BoxIntoVec
            ) | StdItem::Slice(SliceFunction::Repeat)
        ) {
            return Some(vec![types.next()?]);
        }
        // A deque or a heap made empty or with room, or asked for room, grows as a vector does.
        if let StdItem::CollectionMethod(call) = item
            && matches!(
                call.kind,
                CollectionKind::VecDeque | CollectionKind::BinaryHeap
            )
            && matches!(
                call.operation,
                CollectionOperation::New
                    | CollectionOperation::WithCapacity
                    | CollectionOperation::Reserve
                    | CollectionOperation::ReserveExact
                    | CollectionOperation::TryReserve
                    | CollectionOperation::TryReserveExact
            )
        {
            return Some(vec![types.next()?]);
        }
        if matches!(
            item,
            StdItem::Slice(SliceFunction::Concat | SliceFunction::Join)
        ) {
            return Some(vec![element_of(types.nth(1)?)?]);
        }
        // `From` into a vector, of an array or a slice, made at the length of what it is made of.
        if item == StdItem::Num(NumFunction::From) {
            return Some(vec![self.vector_element(types.next()?)?]);
        }
        if item == StdItem::Iter(IterFunction::Partition) {
            return Some(vec![self.vector_element(types.nth(1)?)?]);
        }
        // What `mem::take` leaves in a vector's place is an empty vector, made as `Vec::new()`.
        if item == StdItem::Mem(MemFunction::Take) {
            return Some(vec![self.vector_element(types.next()?)?]);
        }
        if item == StdItem::Iter(IterFunction::Unzip) {
            let (left, right) = (types.nth(3)?, types.next()?);
            return Some(vec![
                self.vector_element(left)?,
                self.vector_element(right)?,
            ]);
        }
        None
    }

    /// The element of `ty`, where it is a vector.
    fn vector_element(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        (StdType::parse(&std_path(self.resolver.tcx, adt.did())) == Some(StdType::Vec))
            .then(|| arguments.types().next())
            .flatten()
    }
}

/// The standard library's unsized types that are their bytes and nothing before them.
pub(in crate::resolve) const BYTE_TEXTS: [&str; 3] = [
    "std::path::Path",
    "std::ffi::os_str::OsStr",
    "core::ffi::c_str::CStr",
];
