//! Layouts composed of atoms (`rydshift_ir::layout::recipe`), for a back end that composes them
//! (`LayoutHanding::Composed`): a type built of type parameters and projections is laid out of
//! theirs as rustc lays out the same parts, so an item needs only its atoms' layouts, and what it
//! needs stays finite whatever types reach it.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    self, GenericArgKind, ParamEnv, Ty, TyCtxt, TyKind, TypeFoldable, TypeFolder,
    TypeSuperFoldable, TypeVisitableExt, TypingEnv, Upcast,
};
use rustc_span::Span;
use rydshift_ir::layout::ArgumentLayout;
use rydshift_ir::layout::recipe::{
    Aggregate, AggregateKind, AggregateRepr, IntegerWidth, LayoutFlag, LayoutNiche, LayoutRecipe,
    MemoryLayout, NamePiece, ReprInteger,
};
use rydshift_ir::link::NeedKind;

use super::associated::{keyed_parameters, projects_projection};
use super::{LayoutNeed, Needs};
use crate::resolve::Resolver;
use crate::resolve::types::closure::upvars;

/// What of a composed type follows from its parts by its impls: `Copy` or `Freeze`.
#[derive(Clone, Copy)]
enum Flagged {
    Copy,
    Freeze,
    /// Free of drop glue. An atom is assumed `Copy` to leave it out, which no type with drop glue
    /// is, and a type free of it holds no part with any.
    DropFree,
}

impl Flagged {
    /// The trait an atom is assumed to meet to leave it out of the flag.
    fn lang_item(self) -> LangItem {
        match self {
            Flagged::Copy | Flagged::DropFree => LangItem::Copy,
            Flagged::Freeze => LangItem::Freeze,
        }
    }
}

/// What a type built of parameters is, as composing reads it.
enum Shape<'tcx> {
    /// A type parameter or a projection, or what cannot be broken further: handed whole.
    Atom,
    /// A type rustc lays out whatever its parameters, as `Vec<T>`.
    Laid(MemoryLayout),
    Tuple(Vec<Ty<'tcx>>),
    Array(Ty<'tcx>, u64),
    /// A struct, an enum or a closure: its variants' field types, and how it is laid out.
    Aggregate {
        variants: Vec<Vec<Ty<'tcx>>>,
        discriminants: Vec<u128>,
        kind: AggregateKind,
        repr: AggregateRepr,
        hides_niche: bool,
    },
}

impl<'tcx> Resolver<'tcx> {
    /// What `ty`, a type of `owner`'s generics that mentions its parameters, is as composing reads
    /// it.
    fn shape(&self, owner: DefId, ty: Ty<'tcx>) -> Shape<'tcx> {
        let tcx = self.tcx;
        let typing_env = TypingEnv::post_analysis(tcx, owner);
        match ty.kind() {
            TyKind::Param(_) | TyKind::Alias(..) => return Shape::Atom,
            _ => {}
        }
        if let Ok(layout) = tcx.layout_of(typing_env.as_query_input(ty)) {
            return Shape::Laid(memory_layout(tcx, &layout));
        }
        match ty.kind() {
            TyKind::Tuple(parts) => Shape::Tuple(parts.iter().collect()),
            TyKind::Array(element, count) => match count.try_to_target_usize(tcx) {
                Some(count) => Shape::Array(*element, count),
                None => Shape::Atom,
            },
            TyKind::Adt(def, arguments) if def.is_struct() || def.is_enum() => {
                let variants = def
                    .variants()
                    .iter()
                    .map(|variant| {
                        variant
                            .fields
                            .iter()
                            .map(|field| {
                                self.settled_type(owner, field.ty(tcx, arguments).skip_norm_wip())
                            })
                            .collect()
                    })
                    .collect();
                let discriminants = if def.is_enum() {
                    def.discriminants(tcx)
                        .map(|(_, discriminant)| discriminant.val)
                        .collect()
                } else {
                    Vec::new()
                };
                let kind = if def.is_enum() {
                    AggregateKind::Enum
                } else {
                    let declared_env = TypingEnv::post_analysis(tcx, def.did());
                    AggregateKind::Struct {
                        maybe_unsized: def.non_enum_variant().tail_opt().is_some_and(|last| {
                            !tcx.type_of(last.did)
                                .instantiate_identity()
                                .skip_norm_wip()
                                .is_sized(tcx, declared_env)
                        }),
                    }
                };
                let repr = def.repr();
                Shape::Aggregate {
                    variants,
                    discriminants,
                    kind,
                    repr: AggregateRepr {
                        repr_c: repr.c(),
                        int: repr.int.map(|int| ReprInteger {
                            width: match rustc_abi::Integer::from_attr(&tcx, int) {
                                rustc_abi::Integer::I8 => IntegerWidth::I8,
                                rustc_abi::Integer::I16 => IntegerWidth::I16,
                                rustc_abi::Integer::I32 => IntegerWidth::I32,
                                rustc_abi::Integer::I64 => IntegerWidth::I64,
                                rustc_abi::Integer::I128 => IntegerWidth::I128,
                            },
                            signed: int.is_signed(),
                        }),
                        pack: repr.pack.map(|pack| pack.bytes()),
                        align: repr.align.map(|align| align.bytes()),
                    },
                    hides_niche: def.is_unsafe_cell() || def.is_unsafe_pinned(),
                }
            }
            TyKind::Closure(_, arguments) | TyKind::CoroutineClosure(_, arguments) => {
                Shape::Aggregate {
                    variants: vec![upvars(ty, arguments)],
                    discriminants: Vec::new(),
                    kind: AggregateKind::Struct {
                        maybe_unsized: false,
                    },
                    repr: AggregateRepr {
                        repr_c: false,
                        int: None,
                        pack: None,
                        align: None,
                    },
                    hides_niche: false,
                }
            }
            _ => Shape::Atom,
        }
    }

    /// The atoms `ty` is built of, which an item that needs `ty`'s layout is handed in its place:
    /// `ty` itself where it is one, none where it is known.
    pub(super) fn atoms(&self, owner: DefId, ty: Ty<'tcx>) -> Vec<Ty<'tcx>> {
        let mut atoms = Vec::new();
        self.collect_atoms(owner, ty, &mut atoms);
        atoms
    }

    fn collect_atoms(&self, owner: DefId, ty: Ty<'tcx>, atoms: &mut Vec<Ty<'tcx>>) {
        if !ty.has_param() {
            return;
        }
        let mut push = |atom: Ty<'tcx>| {
            if !atoms.contains(&atom) {
                atoms.push(atom);
            }
        };
        match self.shape(owner, ty) {
            Shape::Atom => push(ty),
            Shape::Laid(_) => {
                for atom in mentioned_atoms(ty) {
                    push(atom);
                }
            }
            Shape::Tuple(parts) => {
                for part in parts {
                    self.collect_atoms(owner, part, atoms);
                }
            }
            Shape::Array(element, _) => self.collect_atoms(owner, element, atoms),
            Shape::Aggregate { variants, .. } => {
                for atom in mentioned_atoms(ty) {
                    push(atom);
                }
                for field in variants.into_iter().flatten() {
                    self.collect_atoms(owner, field, atoms);
                }
            }
        }
    }

    /// The layout of `ty`, a type of `owner`'s generics that mentions its parameters and is no
    /// atom, composed of what `owner` knows and is handed.
    pub(super) fn recipe(
        &self,
        owner: DefId,
        ty: Ty<'tcx>,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<LayoutRecipe> {
        if !ty.has_param() {
            return self
                .handed(
                    owner,
                    LayoutNeed {
                        ty,
                        kind: NeedKind::Hard,
                    },
                    needs,
                    span,
                )
                .map(LayoutRecipe::Part);
        }
        Some(match self.shape(owner, ty) {
            Shape::Atom => LayoutRecipe::Part(self.atom_need(owner, ty, needs, span)?),
            Shape::Laid(memory) => LayoutRecipe::Laid {
                memory,
                copy: self.flag(owner, ty, Flagged::Copy, needs, span)?,
                freeze: self.flag(owner, ty, Flagged::Freeze, needs, span)?,
                drop_free: self.flag(owner, ty, Flagged::DropFree, needs, span)?,
                name: self.name_template(owner, ty, needs, span)?,
            },
            Shape::Tuple(parts) => LayoutRecipe::Tuple(
                parts
                    .into_iter()
                    .map(|part| self.recipe(owner, part, needs, span))
                    .collect::<Option<_>>()?,
            ),
            Shape::Array(element, count) => LayoutRecipe::Array {
                element: Box::new(self.recipe(owner, element, needs, span)?),
                count,
            },
            Shape::Aggregate {
                variants,
                discriminants,
                kind,
                repr,
                hides_niche,
            } => LayoutRecipe::Aggregate(Box::new(Aggregate {
                kind,
                variants: variants
                    .into_iter()
                    .map(|fields| {
                        fields
                            .into_iter()
                            .map(|field| self.recipe(owner, field, needs, span))
                            .collect::<Option<_>>()
                    })
                    .collect::<Option<_>>()?,
                discriminants,
                repr,
                hides_niche,
                copy: self.flag(owner, ty, Flagged::Copy, needs, span)?,
                freeze: self.flag(owner, ty, Flagged::Freeze, needs, span)?,
                drop_free: self.flag(owner, ty, Flagged::DropFree, needs, span)?,
                name: self.name_template(owner, ty, needs, span)?,
            })),
        })
    }

    /// The need of `owner` that holds the atom `atom`, or, built of the own parameters of an
    /// associated type a bound of which the site being settled proves, what each use of the bound
    /// hands of it (`associated.rs`).
    pub(super) fn atom_need(
        &self,
        owner: DefId,
        atom: Ty<'tcx>,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<ArgumentLayout> {
        if let Some(held) = self.scoped_atom(owner, atom, needs, span) {
            return held;
        }
        if projects_projection(atom) {
            let parameters = keyed_parameters(self.tcx, atom);
            let layouts = parameters
                .iter()
                .map(|parameter| {
                    let need = LayoutNeed {
                        ty: *parameter,
                        kind: NeedKind::Whole,
                    };
                    self.handed(owner, need, needs, span)
                })
                .collect::<Option<Vec<_>>>()?;
            return Some(ArgumentLayout::Tabled(Box::new(
                self.tabled_layout(owner, atom, parameters, layouts),
            )));
        }
        let held = needs
            .get(&owner)
            .and_then(|needed| {
                needed
                    .iter()
                    .position(|need: &LayoutNeed<'tcx>| need.ty == atom)
            })
            .map(ArgumentLayout::Need);
        if held.is_none() {
            self.error_in(owner, span, "rydshift: a layout its item is not handed");
        }
        held
    }

    /// Whether `ty` is `Copy`, `Freeze`, or free of drop glue: always, never, or where each of the
    /// atoms it holds that it depends on is.
    fn flag(
        &self,
        owner: DefId,
        ty: Ty<'tcx>,
        flagged: Flagged,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<LayoutFlag> {
        let tcx = self.tcx;
        let holds = |assumed: &[Ty<'tcx>]| -> bool {
            let typing_env = TypingEnv::post_analysis(tcx, owner);
            let trait_def = tcx.require_lang_item(flagged.lang_item(), span);
            let clauses = assumed.iter().map(|atom| {
                let clause: ty::Clause<'tcx> =
                    ty::TraitRef::new(tcx, trait_def, [*atom]).upcast(tcx);
                clause
            });
            let param_env = ParamEnv::new(tcx, typing_env.param_env.caller_bounds().chain(clauses));
            let assuming = TypingEnv::new(param_env, typing_env.typing_mode());
            match flagged {
                Flagged::Copy => tcx.type_is_copy_modulo_regions(assuming, ty),
                Flagged::Freeze => ty.is_freeze(tcx, assuming),
                Flagged::DropFree => !ty.needs_drop(tcx, assuming),
            }
        };
        if holds(&[]) {
            return Some(LayoutFlag::Always);
        }
        let atoms = mentioned_atoms(ty);
        if !holds(&atoms) {
            return Some(LayoutFlag::Never);
        }
        let mut required = Vec::new();
        for (index, atom) in atoms.iter().enumerate() {
            let others: Vec<Ty<'tcx>> = atoms
                .iter()
                .enumerate()
                .filter(|(other, _)| *other != index)
                .map(|(_, other)| *other)
                .collect();
            if !holds(&others) {
                required.push(LayoutRecipe::Part(
                    self.atom_need(owner, *atom, needs, span)?,
                ));
            }
        }
        Some(LayoutFlag::WhereEach(required))
    }

    /// `ty`'s name as rustc writes it, each atom it holds a hole its name fills.
    fn name_template(
        &self,
        owner: DefId,
        ty: Ty<'tcx>,
        needs: &Needs<'tcx>,
        span: Span,
    ) -> Option<Vec<NamePiece>> {
        let atoms = mentioned_atoms(ty);
        let markers: Vec<Ty<'tcx>> = (0..)
            .take(atoms.len())
            .map(|position| marker(self.tcx, position))
            .collect();
        let marked = ty.fold_with(&mut Marking {
            tcx: self.tcx,
            atoms: &atoms,
            markers: &markers,
        });
        let written = rustc_const_eval::util::type_name(self.tcx, marked);
        let holes: Vec<String> = markers
            .iter()
            .map(|marker| rustc_const_eval::util::type_name(self.tcx, *marker))
            .collect();
        let mut pieces = Vec::new();
        let mut rest = written.as_str();
        while let Some((start, position, hole)) = holes
            .iter()
            .enumerate()
            .filter_map(|(position, hole)| Some((rest.find(hole.as_str())?, position, hole)))
            .min_by_key(|(start, _, _)| *start)
        {
            let Some((text, after)) = rest
                .split_at_checked(start)
                .and_then(|(text, after)| Some((text, after.split_at_checked(hole.len())?.1)))
            else {
                self.error_in(
                    owner,
                    span,
                    "rydshift: a type's name with a hole of no part",
                );
                return None;
            };
            if !text.is_empty() {
                pieces.push(NamePiece::Text(text.to_owned()));
            }
            let Some(atom) = atoms.get(position) else {
                self.error_in(
                    owner,
                    span,
                    "rydshift: a type's name with a hole of no part",
                );
                return None;
            };
            pieces.push(NamePiece::Part(Box::new(LayoutRecipe::Part(
                self.atom_need(owner, *atom, needs, span)?,
            ))));
            rest = after;
        }
        if !rest.is_empty() {
            pieces.push(NamePiece::Text(rest.to_owned()));
        }
        Some(pieces)
    }
}

/// What stands for the atom at `position` in a name template: an array of units of a length no
/// type a program names has, whose name `type_name` writes in the atom's place.
fn marker(tcx: TyCtxt<'_>, position: u64) -> Ty<'_> {
    Ty::new_array(tcx, tcx.types.unit, u64::MAX.saturating_sub(position))
}

/// The type parameters and projections `ty` mentions, each whole, in the order it meets them.
/// Whether `ty`'s identity is no function of its atoms' and the type its item writes: a const
/// parameter it holds, or a constant computed of one, is no atom.
pub(super) fn holds_const_parameter(ty: Ty<'_>) -> bool {
    ty.walk()
        .any(|part| matches!(part.kind(), GenericArgKind::Const(constant) if constant.has_param()))
}

fn mentioned_atoms(ty: Ty<'_>) -> Vec<Ty<'_>> {
    let mut atoms = Vec::new();
    let mut walker = ty.walk();
    while let Some(part) = walker.next() {
        if let GenericArgKind::Type(part) = part.kind()
            && matches!(part.kind(), TyKind::Param(_) | TyKind::Alias(..))
        {
            if !atoms.contains(&part) {
                atoms.push(part);
            }
            walker.skip_current_subtree();
        }
    }
    atoms
}

/// Replaces each atom of a type with a parameter its name marks, so the printer writes a hole.
struct Marking<'a, 'tcx> {
    tcx: TyCtxt<'tcx>,
    atoms: &'a [Ty<'tcx>],
    markers: &'a [Ty<'tcx>],
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Marking<'_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        match self
            .atoms
            .iter()
            .position(|atom| *atom == ty)
            .and_then(|position| self.markers.get(position))
        {
            Some(marker) => *marker,
            None => ty.super_fold_with(self),
        }
    }
}

/// What composing reads of a layout rustc computed.
pub(super) fn memory_layout<'tcx>(
    tcx: TyCtxt<'tcx>,
    layout: &rustc_middle::ty::layout::TyAndLayout<'tcx>,
) -> MemoryLayout {
    MemoryLayout {
        size: layout.size.bytes(),
        align: layout.align.abi.bytes(),
        niche: layout.largest_niche.map(|niche| LayoutNiche {
            offset: niche.offset.bytes(),
            bytes: u8::try_from(niche.value.size(&tcx).bytes()).unwrap_or(u8::MAX),
            start: niche.valid_range.start,
            end: niche.valid_range.end,
        }),
        uninhabited: layout.is_uninhabited(),
    }
}
