//! How the elements of a collection are measured: by the size, the alignment and the fields of the
//! types that hold them, which rustc lays out where they are known and the item is handed the
//! layouts of where they are generic.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_hir::def_id::DefId;
use rustc_middle::ty::layout::LayoutCx;
use rustc_middle::ty::{Ty, TyKind, TypeVisitableExt, TypingEnv};
use rustc_span::{Span, sym};
use rydshift_ir::body::{ElementLayout, HandedBytes, HandedLayout, LaidElements};
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};

use crate::resolve::Resolver;
use crate::resolve::body::BodyResolver;
use crate::resolve::classify::crossing::std_type_of;
use crate::resolve::layouts::DemandKind;

/// The layout of a collection's elements, each measure one of those of `layouts`.
pub(super) struct Measured<'tcx> {
    pub(super) layouts: Vec<Ty<'tcx>>,
    pub(super) elements: ElementLayout<HandedBytes>,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Records `measured` for the expression at `span` being resolved.
    pub(super) fn record_measured(&mut self, measured: Measured<'tcx>, span: Span) {
        match self.measures().laid_elements(measured, span) {
            Some(LaidElements::Known(layout)) => self.pending.layouts.push(layout),
            Some(LaidElements::Handed(layout)) => self.pending.handed.push(layout),
            None => {}
        }
    }

    /// What measures the types this body names.
    pub(super) fn measures(&self) -> Measures<'_, 'tcx> {
        Measures {
            resolver: self.resolver,
            typing_env: self.typing_env,
            owner: self.owner,
        }
    }
}

/// What measures types as `owner`, a body or an item, sees them.
#[derive(Clone, Copy)]
pub(in crate::resolve) struct Measures<'r, 'tcx> {
    pub(in crate::resolve) resolver: &'r Resolver<'tcx>,
    pub(in crate::resolve) typing_env: TypingEnv<'tcx>,
    pub(in crate::resolve) owner: DefId,
}

impl<'tcx> Measures<'_, 'tcx> {
    /// How what a `Cow` lends lies: the elements of a slice, in a row, or where it holds what it owns.
    /// Text says where it lies itself.
    fn cow_layout(self, holder: Ty<'tcx>) -> Option<Measured<'tcx>> {
        if std_type_of(self.resolver.tcx, holder)? != StdType::Cow {
            return None;
        }
        let borrowed = first_argument(holder)?;
        if borrowed.is_slice() {
            return row_layout(borrowed);
        }
        let TyKind::Adt(adt, _) = holder.kind() else {
            return None;
        };
        let (owned, _) = adt
            .variants()
            .iter_enumerated()
            .find(|(_, variant)| variant.name.as_str() == "Owned")?;
        let owned = HandedBytes::Field {
            layout: 0,
            variant: owned.index(),
            field: 0,
        };
        // A `Cow` is sized whatever it borrows, so one of a type parameter lies as the caller hands,
        // where that parameter may be unsized.
        let laid = borrowed.is_sized(self.resolver.tcx, self.typing_env)
            || matches!(borrowed.kind(), TyKind::Param(_) | TyKind::Alias(..));
        laid.then(|| Measured {
            layouts: vec![holder],
            elements: ElementLayout::Payloads {
                size: HandedBytes::Size { layout: 0 },
                first: owned,
                second: owned,
            },
        })
    }

    /// Where the value a lazy cell or lock makes lies in it: in the `Init` of a cell's state, which is
    /// all of the cell, and in a lock's `data`, beside its `Once`.
    pub(super) fn lazy_layout(self, holder: Ty<'tcx>) -> Option<Measured<'tcx>> {
        let (within, value) = match std_type_of(self.resolver.tcx, holder)? {
            StdType::LazyLock => (holder, struct_field(holder, "data")?),
            StdType::LazyCell => {
                let state = first_argument(self.field_named(holder, "state")?)?;
                let TyKind::Adt(adt, _) = state.kind() else {
                    return None;
                };
                let (init, _) = adt
                    .variants()
                    .iter_enumerated()
                    .find(|(_, variant)| variant.name.as_str() == "Init")?;
                (
                    state,
                    HandedBytes::Field {
                        layout: 0,
                        variant: init.index(),
                        field: 0,
                    },
                )
            }
            _ => return None,
        };
        Some(Measured {
            layouts: vec![within],
            elements: ElementLayout::Payloads {
                size: HandedBytes::Size { layout: 0 },
                first: value,
                second: value,
            },
        })
    }

    /// How the elements lie that the standard library's impl of `lending` for `holder` lends one,
    /// or a run, of: what the impl's record places what it lends by. `None` where it lends no
    /// element, and where the crate makes no addresses.
    pub(in crate::resolve) fn lent_elements(
        self,
        lending: StdTrait,
        holder: Ty<'tcx>,
        span: Span,
    ) -> Option<LaidElements> {
        let tcx = self.resolver.tcx;
        let index = matches!(lending, StdTrait::Index | StdTrait::IndexMut);
        let lends = index
            || matches!(
                lending,
                StdTrait::Deref
                    | StdTrait::DerefMut
                    | StdTrait::View(
                        ViewTrait::AsRef
                            | ViewTrait::AsMut
                            | ViewTrait::Borrow
                            | ViewTrait::BorrowMut
                    )
            )
            // The vector a slice's `ToOwned` makes lends its elements by the `Borrow` of the record.
            || lending == StdTrait::ToOwned && holder.is_slice();
        if !lends || !self.resolver.makes_addresses() {
            return None;
        }
        let row = match holder.kind() {
            TyKind::Slice(_) | TyKind::Array(..) => true,
            TyKind::Adt(adt, _) => tcx.is_diagnostic_item(sym::Vec, adt.did()),
            _ => false,
        };
        let measured = if row {
            row_layout(holder)
        } else if index {
            self.held_layout(holder)
        } else if let Some(owned) = self.cow_layout(holder) {
            Some(owned)
        } else if matches!(lending, StdTrait::Deref | StdTrait::DerefMut) {
            self.lazy_layout(holder)
        } else {
            None
        };
        self.laid_elements(measured?, span)
    }

    /// `measured` at `span`, laid out by rustc or by what the item is handed, which it is only
    /// where the crate makes addresses.
    pub(super) fn laid_elements(
        self,
        measured: Measured<'tcx>,
        span: Span,
    ) -> Option<LaidElements> {
        let Measured { layouts, elements } = measured;
        if layouts.iter().any(|layout| layout.has_param()) {
            return self.resolver.makes_addresses().then(|| {
                let site =
                    self.resolver
                        .layout_site(self.owner, span, DemandKind::Standard(layouts));
                LaidElements::Handed(HandedLayout { site, elements })
            });
        }
        let cx = LayoutCx::new(self.resolver.tcx, self.typing_env);
        let known = elements.measured(|bytes| match bytes {
            HandedBytes::Size { layout } => {
                Some(self.laid_out(*layouts.get(layout)?)?.size.bytes())
            }
            HandedBytes::Align { layout } => {
                Some(self.laid_out(*layouts.get(layout)?)?.align.abi.bytes())
            }
            HandedBytes::Field {
                layout,
                variant,
                field,
            } => Some(
                self.laid_out(*layouts.get(layout)?)?
                    .for_variant(&cx, VariantIdx::from_usize(variant))
                    .fields
                    .offset(field)
                    .bytes(),
            ),
        });
        known.map(LaidElements::Known)
    }

    /// How what `receiver`, a collection of `kind`, holds lies.
    pub(super) fn collection_layout(
        self,
        kind: CollectionKind,
        receiver: Ty<'tcx>,
    ) -> Option<Measured<'tcx>> {
        match kind {
            CollectionKind::VecDeque | CollectionKind::BinaryHeap => row_layout(receiver),
            CollectionKind::LinkedList => self.link_layout(receiver),
            CollectionKind::HashMap | CollectionKind::HashSet => self.entry_layout(receiver, kind),
            CollectionKind::BTreeMap => self.node_layout(receiver),
            CollectionKind::BTreeSet => self
                .field_named(receiver, "map")
                .and_then(|map| self.node_layout(map)),
        }
    }

    /// How what `holder` holds lies, where it is a collection of the standard library's whose types
    /// name no parameter.
    pub(in crate::resolve) fn known_layout(
        self,
        holder: Ty<'tcx>,
        span: Span,
    ) -> Option<ElementLayout> {
        match self.laid_elements(self.held_layout(holder)?, span)? {
            LaidElements::Known(layout) => Some(layout),
            LaidElements::Handed(_) => None,
        }
    }

    /// How what `holder` holds lies, where it is a collection of the standard library's.
    pub(super) fn held_layout(self, holder: Ty<'tcx>) -> Option<Measured<'tcx>> {
        std_type_of(self.resolver.tcx, holder)
            .and_then(CollectionKind::of_std)
            .and_then(|kind| self.collection_layout(kind, holder))
    }

    /// The entries of a hash map, `(K, V)`, or of a hash set, `(T, ())`, as hashbrown keeps them.
    pub(super) fn entry_layout(
        self,
        receiver: Ty<'tcx>,
        kind: CollectionKind,
    ) -> Option<Measured<'tcx>> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(_, arguments) = receiver.kind() else {
            return None;
        };
        let mut parts = arguments.types();
        let key = parts.next()?;
        let value = if kind == CollectionKind::HashSet {
            tcx.types.unit
        } else {
            parts.next()?
        };
        let field = |field: usize| HandedBytes::Field {
            layout: 0,
            variant: 0,
            field,
        };
        Some(Measured {
            layouts: vec![Ty::new_tup(tcx, &[key, value])],
            elements: ElementLayout::Entries {
                size: HandedBytes::Size { layout: 0 },
                align: HandedBytes::Align { layout: 0 },
                key: field(0),
                value: field(1),
            },
        })
    }

    /// The nodes of a B-tree map: its `LeafNode<K, V>`, reached through its root's `NodeRef`.
    pub(super) fn node_layout(self, map: Ty<'tcx>) -> Option<Measured<'tcx>> {
        let TyKind::Adt(_, arguments) = map.kind() else {
            return None;
        };
        let mut parts = arguments.types();
        let (key, value) = (parts.next()?, parts.next()?);
        let root = self.field_named(map, "root")?;
        let node_ref = first_argument(root)?;
        let leaf = first_argument(self.field_named(node_ref, "node")?)?;
        Some(Measured {
            layouts: vec![leaf, key, value],
            elements: ElementLayout::Nodes {
                node: HandedBytes::Size { layout: 0 },
                key: HandedBytes::Size { layout: 1 },
                value: HandedBytes::Size { layout: 2 },
                keys: struct_field(leaf, "keys")?,
                values: struct_field(leaf, "vals")?,
            },
        })
    }

    /// Where an element of the linked list `list` lies in its node, reached through its head's
    /// `Option<NonNull<Node<T>>>`.
    fn link_layout(self, list: Ty<'tcx>) -> Option<Measured<'tcx>> {
        let node = first_argument(first_argument(self.field_named(list, "head")?)?)?;
        self.cell_layout(node, "element")
    }

    /// The type of the field `name` of the struct `ty`.
    fn field_named(self, ty: Ty<'tcx>, name: &str) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let TyKind::Adt(adt, arguments) = ty.kind() else {
            return None;
        };
        if !adt.is_struct() {
            return None;
        }
        adt.non_enum_variant()
            .fields
            .iter()
            .find(|field| field.name.as_str() == name)
            .map(|field| field.ty(tcx, arguments).skip_normalization())
    }

    fn laid_out(self, ty: Ty<'tcx>) -> Option<rustc_middle::ty::layout::TyAndLayout<'tcx>> {
        let tcx = self.resolver.tcx;
        tcx.layout_of(
            self.typing_env
                .as_query_input(tcx.erase_and_anonymize_regions(ty)),
        )
        .ok()
    }
}

/// The first type argument of `ty`, an `Option` or a pointer of the standard library's.
fn first_argument(ty: Ty<'_>) -> Option<Ty<'_>> {
    match ty.kind() {
        TyKind::Adt(_, arguments) => arguments.types().next(),
        _ => None,
    }
}

/// The elements of a slice, an array, a vector, a deque or a heap, in a row.
pub(super) fn row_layout(receiver: Ty<'_>) -> Option<Measured<'_>> {
    let element = match receiver.kind() {
        TyKind::Slice(element) | TyKind::Array(element, _) => *element,
        TyKind::Adt(_, arguments) => arguments.types().next()?,
        _ => return None,
    };
    Some(Measured {
        layouts: vec![element],
        elements: ElementLayout::Row {
            size: HandedBytes::Size { layout: 0 },
            align: HandedBytes::Align { layout: 0 },
        },
    })
}

/// The field `name` of the struct `holder`, the first of the layouts measured.
pub(super) fn struct_field(holder: Ty<'_>, name: &str) -> Option<HandedBytes> {
    let TyKind::Adt(adt, _) = holder.kind() else {
        return None;
    };
    let field =
        adt.non_enum_variant().fields.iter_enumerated().find_map(
            |(index, field): (FieldIdx, _)| (field.name.as_str() == name).then_some(index),
        )?;
    Some(HandedBytes::Field {
        layout: 0,
        variant: 0,
        field: field.index(),
    })
}
