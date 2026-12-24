//! Where the parts of what an export is lent lie on the program's target, for a shared reference
//! the island gives back into one (`rydshift_ir::island::lent_layouts`).

use rustc_abi::VariantIdx;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::layout::{LayoutCx, TyAndLayout};
use rustc_middle::ty::{self, Ty, TyKind, TypeVisitableExt, TypingEnv};
use rustc_span::Span;
use rydshift_ir::island::lent_layouts::{ElementsKept, LentLayout, LentPart, LentParts};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::types::Type;

use super::Crosser;
use super::normalized::field_type;
use crate::resolve::calls::element_layouts::measures::Measures;

impl<'tcx> Crosser<'_, 'tcx> {
    /// The layouts of the types a reference `def` gives back may be into of what it takes,
    /// `inputs` typed in `env`: of what each reference in them refers to, and of its parts. One of
    /// a type parameter's has none here.
    pub(super) fn lent_layouts(
        &self,
        def: LocalDefId,
        inputs: &[Ty<'tcx>],
        env: TypingEnv<'tcx>,
    ) -> Vec<LentLayout> {
        let _declaration = self.resolver.declaring(def.to_def_id());
        let mut laying = Laying {
            crosser: self,
            env,
            owner: def.to_def_id(),
            span: self.tcx().def_span(def),
            seen: Vec::new(),
            layouts: Vec::new(),
        };
        let mut pending: Vec<Ty<'tcx>> = inputs.to_vec();
        while let Some(ty) = pending.pop() {
            pending.extend(laying.parts_of(ty));
        }
        laying.layouts
    }
}

struct Laying<'laying, 'resolver, 'tcx> {
    crosser: &'laying Crosser<'resolver, 'tcx>,
    env: TypingEnv<'tcx>,
    owner: DefId,
    span: Span,
    seen: Vec<Ty<'tcx>>,
    layouts: Vec<LentLayout>,
}

impl<'tcx> Laying<'_, '_, 'tcx> {
    /// The types of the parts of `ty`, whose layout is kept the first time it is met.
    fn parts_of(&mut self, ty: Ty<'tcx>) -> Vec<Ty<'tcx>> {
        let tcx = self.crosser.tcx();
        let ty = tcx.erase_and_anonymize_regions(ty);
        if self.seen.contains(&ty) || ty.has_param() {
            return Vec::new();
        }
        self.seen.push(ty);
        if let ty::Ref(_, pointee, _) = ty.kind() {
            return vec![*pointee];
        }
        // What a shared allocation holds is found by the allocation's link, not through its pointer.
        if let (TyKind::Adt(_, arguments), Some(StdType::Rc | StdType::Weak)) =
            (ty.kind(), self.crosser.std_type(ty))
        {
            return arguments.types().next().into_iter().collect();
        }
        let Some((parts, types)) = self.laid(ty) else {
            return Vec::new();
        };
        let ty = self.named(ty);
        self.layouts.push(LentLayout { ty, parts });
        types
    }

    /// Where the parts of `ty` lie, with their types: none of a type with no part a reference is
    /// found in.
    fn laid(&self, ty: Ty<'tcx>) -> Option<(LentParts, Vec<Ty<'tcx>>)> {
        let tcx = self.crosser.tcx();
        match ty.kind() {
            TyKind::Tuple(fields) => {
                let layout = self.layout_of(ty)?;
                let types: Vec<_> = fields.iter().collect();
                Some((LentParts::Fields(self.fields(&layout, &types)), types))
            }
            TyKind::Array(element, _) => self.elements(*element, ElementsKept::Within),
            TyKind::Slice(element) => self.elements(*element, ElementsKept::Apart),
            TyKind::Adt(adt, arguments) => {
                let variants = || {
                    let mut types = Vec::new();
                    let variants = adt
                        .variants()
                        .iter_enumerated()
                        .map(|(index, variant)| {
                            let held: Vec<_> = variant
                                .fields
                                .iter()
                                .map(|field| field_type(tcx, field, arguments))
                                .collect();
                            let fields = self.fields(&self.variant(ty, index)?, &held);
                            types.extend(held);
                            Some((variant.name.to_string(), fields))
                        })
                        .collect::<Option<Vec<_>>>()?;
                    Some((variants, types))
                };
                match self.crosser.std_type(ty) {
                    Some(StdType::Option | StdType::Result) => {
                        let (variants, types) = variants()?;
                        Some((LentParts::Variants(variants), types))
                    }
                    Some(StdType::Vec) => {
                        self.elements(arguments.types().next()?, ElementsKept::Apart)
                    }
                    Some(StdType::Box) => {
                        let held = arguments.types().next()?;
                        match held.kind() {
                            TyKind::Slice(element) => self.elements(*element, ElementsKept::Apart),
                            _ => Some((LentParts::Boxed(self.named(held)), vec![held])),
                        }
                    }
                    Some(standard) => self.collection(ty, standard),
                    None if adt.is_enum() => {
                        let (variants, types) = variants()?;
                        Some((LentParts::Variants(variants), types))
                    }
                    None if adt.is_struct() => {
                        let (mut variants, types) = variants()?;
                        Some((LentParts::Fields(variants.pop()?.1), types))
                    }
                    None => None,
                }
            }
            _ => None,
        }
    }

    /// How what `ty`, a collection of the standard library's, holds lies.
    fn collection(&self, ty: Ty<'tcx>, standard: StdType) -> Option<(LentParts, Vec<Ty<'tcx>>)> {
        let count = match CollectionKind::of_std(standard)? {
            CollectionKind::HashMap | CollectionKind::BTreeMap => 2,
            CollectionKind::HashSet
            | CollectionKind::BTreeSet
            | CollectionKind::VecDeque
            | CollectionKind::BinaryHeap
            | CollectionKind::LinkedList => 1,
        };
        let TyKind::Adt(_, arguments) = ty.kind() else {
            return None;
        };
        let held: Vec<_> = arguments.types().take(count).collect();
        let measures = Measures {
            resolver: self.crosser.resolver,
            typing_env: self.env,
            owner: self.owner,
        };
        let layout = measures.known_layout(ty, self.span)?;
        let parts = LentParts::Collection {
            held: held.iter().map(|held| self.named(*held)).collect(),
            layout,
        };
        Some((parts, held))
    }

    fn elements(
        &self,
        element: Ty<'tcx>,
        kept: ElementsKept,
    ) -> Option<(LentParts, Vec<Ty<'tcx>>)> {
        let layout = self.layout_of(element)?;
        Some((
            LentParts::Elements {
                element: self.named(element),
                size: layout.size.bytes(),
                align: layout.align.abi.bytes(),
                kept,
            },
            vec![element],
        ))
    }

    /// The fields of `layout`, of the types `types`, in the order they are declared.
    fn fields(&self, layout: &TyAndLayout<'tcx>, types: &[Ty<'tcx>]) -> Vec<LentPart> {
        types
            .iter()
            .enumerate()
            .map(|(index, ty)| LentPart {
                offset: layout.fields.offset(index).bytes(),
                ty: self.named(*ty),
            })
            .collect()
    }

    fn variant(&self, ty: Ty<'tcx>, index: VariantIdx) -> Option<TyAndLayout<'tcx>> {
        let cx = LayoutCx::new(self.crosser.tcx(), self.env);
        Some(self.layout_of(ty)?.for_variant(&cx, index))
    }

    fn layout_of(&self, ty: Ty<'tcx>) -> Option<TyAndLayout<'tcx>> {
        let tcx = self.crosser.tcx();
        let ty = tcx.erase_and_anonymize_regions(ty);
        tcx.layout_of(self.env.as_query_input(ty)).ok()
    }

    /// `ty` as the IR names it. One it has no name for is refused where the item is resolved.
    fn named(&self, ty: Ty<'tcx>) -> Type {
        let resolver = self.crosser.resolver;
        resolver.quietly(|| resolver.resolve_type(ty, self.span))
    }
}
