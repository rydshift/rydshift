//! What a worker's messages are: each a copy of a value, written as its bytes on one side and
//! read back on the other, as the platform's `post` says. A value crosses when every part of it
//! is a value of its own: scalars, text, the standard library's collections, cells and values,
//! and the structs and enums of any translated crate made of them.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Ty, TyKind, TypingEnv, Unnormalized};
use rustc_span::{Span, sym};
use rydshift_ir::call::Proof;
use rydshift_ir::need::Need;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::Type;

mod parts;

use crate::resolve::Resolver;
use crate::resolve::paths::std_path;
use parts::{Held, Parts, is_adapter, is_lent, is_owning, is_repeating, parts};

/// Where a message's type is read: by the item `owner`, in its typing environment. Its type
/// parameters cross by the codecs it is handed of them where `handed` says so.
#[derive(Clone, Copy)]
pub(in crate::resolve) struct MessageCx<'r, 'tcx> {
    pub(in crate::resolve) resolver: &'r Resolver<'tcx>,
    pub(in crate::resolve) typing_env: TypingEnv<'tcx>,
    pub(in crate::resolve) owner: DefId,
    pub(in crate::resolve) handed: Handed,
}

/// Whether a message's type parameters cross by the codecs their item is handed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::resolve) enum Handed {
    No,
    Codecs,
}

/// A walk of a message's type: the records its decoded collections keep, and the types it is
/// inside of, which a recursive type reaches again.
pub(in crate::resolve) struct Messages<'tcx> {
    pub(in crate::resolve) proofs: Vec<Proof>,
    proved: Vec<(StdTrait, Ty<'tcx>)>,
    within: Vec<DefId>,
}

impl Messages<'_> {
    pub(in crate::resolve) fn new() -> Self {
        Messages {
            proofs: Vec::new(),
            proved: Vec::new(),
            within: Vec::new(),
        }
    }
}

/// A part of a message that does not cross, and why.
#[derive(Clone, Copy)]
pub(in crate::resolve) enum Uncopied<'tcx> {
    /// A place in the memory of the side that sends it, or what shares one: a pointer, a
    /// borrow that may change it, a closure, what holds a lock or a thread, a channel's end, a
    /// value held in this side's island or by the platform. The other side has no copy of it.
    Place(Ty<'tcx>),
    /// A type the type parameters around the spawn choose.
    Chosen(Ty<'tcx>),
    /// A value of the standard library the runtime writes no codec of yet.
    Unwritten(Ty<'tcx>),
}

/// Why `uncopied`, a part of the message `message`, does not cross.
pub(in crate::resolve) fn uncopied_message<'tcx>(
    uncopied: Uncopied<'tcx>,
    message: Ty<'tcx>,
) -> String {
    let (Uncopied::Place(part) | Uncopied::Chosen(part) | Uncopied::Unwritten(part)) = uncopied;
    let whole = if part == message {
        String::new()
    } else {
        format!(", in `{message}`")
    };
    match uncopied {
        Uncopied::Place(_) => format!(
            "rydshift: a worker's messages cross as copies, and `{part}` is a place in the memory of the side that sends it, which the other side has no copy of{whole}"
        ),
        Uncopied::Chosen(_) => format!(
            "rydshift: a worker's messages cross as the bytes of their type, and `{part}` names no type a codec can be written of{whole}"
        ),
        Uncopied::Unwritten(_) => format!(
            "rydshift: a worker's messages cross as copies, and the runtime writes no copy of `{part}` yet{whole}"
        ),
    }
}

impl<'tcx> MessageCx<'_, 'tcx> {
    fn ty(&self, ty: Ty<'tcx>, span: Span) -> Type {
        self.resolver.resolve_type(ty, span)
    }

    fn try_prove(&self, trait_id: StdTrait, ty: Ty<'tcx>, span: Span) -> Option<Proof> {
        self.resolver.try_prove_in(self.owner, trait_id, ty, span)
    }

    /// The part of `ty` that does not cross, if one, with what a decoded collection of `ty`
    /// keeps gathered into `messages`.
    pub(in crate::resolve) fn uncopied(
        &self,
        ty: Ty<'tcx>,
        messages: &mut Messages<'tcx>,
        span: Span,
    ) -> Option<Uncopied<'tcx>> {
        let tcx = self.resolver.tcx;
        let ty = tcx
            .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(ty))
            .unwrap_or(ty);
        match ty.kind() {
            // A `!` is a value no message holds, so its codec is never asked.
            TyKind::Bool
            | TyKind::Char
            | TyKind::Int(_)
            | TyKind::Uint(_)
            | TyKind::Float(_)
            | TyKind::Str
            | TyKind::Never => None,
            TyKind::Tuple(fields) => fields
                .iter()
                .find_map(|field| self.uncopied(field, messages, span)),
            // What is borrowed crosses as what it borrows, as a box's value does.
            TyKind::Ref(_, pointee, ty::Mutability::Not) => self.uncopied(*pointee, messages, span),
            TyKind::Slice(element) | TyKind::Array(element, _) => {
                self.uncopied(*element, messages, span)
            }
            TyKind::Adt(adt, args) => {
                let path = std_path(tcx, adt.did());
                // A value of threads where the language has none is held in this side's island.
                if Need::of_std_type(&path).is_some_and(|need| !self.resolver.expresses(need)) {
                    return Some(Uncopied::Place(ty));
                }
                match StdType::parse(&path) {
                    Some(standard) => self.standard_uncopied(standard, ty, args, messages, span),
                    None => self.adt_uncopied(adt.did(), ty, args, messages, span),
                }
            }
            TyKind::Foreign(_)
            | TyKind::RawPtr(..)
            | TyKind::Ref(_, _, ty::Mutability::Mut)
            | TyKind::Closure(..)
            | TyKind::CoroutineClosure(..)
            | TyKind::Coroutine(..)
            | TyKind::CoroutineWitness(..) => Some(Uncopied::Place(ty)),
            // A type parameter, and a projection of one, crosses by the codec its item is handed.
            TyKind::Param(_) if self.handed == Handed::Codecs => None,
            TyKind::Alias(_, alias)
                if self.handed == Handed::Codecs
                    && matches!(alias.kind, ty::AliasTyKind::Projection { .. }) =>
            {
                None
            }
            TyKind::Alias(..)
            | TyKind::Param(_)
            | TyKind::Bound(..)
            | TyKind::Placeholder(_)
            | TyKind::Infer(_) => Some(Uncopied::Chosen(ty)),
            // A function crosses as the key its program registered it under, which names the same
            // code on the other side.
            TyKind::FnDef(..) | TyKind::FnPtr(..) => None,
            // An object that may be sent to another thread crosses as the value it was made of,
            // which the place it was made at registers the copy of; any other shares this side's.
            TyKind::Dynamic(predicates, ..) => {
                let send = tcx.get_diagnostic_item(sym::Send);
                if predicates.auto_traits().any(|auto| Some(auto) == send) {
                    None
                } else {
                    Some(Uncopied::Place(ty))
                }
            }
            TyKind::Pat(..) | TyKind::UnsafeBinder(_) | TyKind::Error(_) => {
                Some(Uncopied::Unwritten(ty))
            }
        }
    }

    /// A struct or an enum of a translated crate crosses as its fields, unless its values stay
    /// in an island or it is the platform's.
    fn adt_uncopied(
        &self,
        def_id: DefId,
        ty: Ty<'tcx>,
        args: ty::GenericArgsRef<'tcx>,
        messages: &mut Messages<'tcx>,
        span: Span,
    ) -> Option<Uncopied<'tcx>> {
        let resolver = self.resolver;
        if resolver.stays_in_island(def_id) || matches!(self.ty(ty, span), Type::Host(_)) {
            return Some(Uncopied::Place(ty));
        }
        if !resolver.is_user(def_id) {
            return Some(Uncopied::Unwritten(ty));
        }
        if messages.within.contains(&def_id) {
            return None;
        }
        messages.within.push(def_id);
        let part = resolver.tcx.adt_def(def_id).all_fields().find_map(|field| {
            self.uncopied(
                field.ty(resolver.tcx, args).skip_normalization(),
                messages,
                span,
            )
        });
        let _left = messages.within.pop();
        part
    }

    fn standard_uncopied(
        &self,
        standard: StdType,
        ty: Ty<'tcx>,
        args: ty::GenericArgsRef<'tcx>,
        messages: &mut Messages<'tcx>,
        span: Span,
    ) -> Option<Uncopied<'tcx>> {
        let types: Vec<Ty<'tcx>> = args.types().collect();
        // An adapter crosses as its own state and its sources', each of which must be one of the
        // runtime's iterators a copy is written of.
        if is_adapter(standard) && !types.iter().all(|source| self.stepped_source(*source)) {
            return Some(Uncopied::Unwritten(ty));
        }
        // The IR names no pattern of a search of text but `Split`'s, so one by a function has
        // no codec of that function to cross with.
        if standard == StdType::Iterated(StdIterator::StrPieces) && !self.stepped_source(ty) {
            return Some(Uncopied::Unwritten(ty));
        }
        let held = match parts(standard) {
            Parts::Own => return None,
            Parts::Place => return Some(Uncopied::Place(ty)),
            Parts::Unwritten => return Some(Uncopied::Unwritten(ty)),
            Parts::Held(Held::All) => types.as_slice(),
            Parts::Held(Held::First(count)) => types.get(..count).unwrap_or_default(),
        };
        // A key's records, and those of what builds a hash map's hashers.
        if let (StdType::HashMap, [key, _, state]) | (StdType::HashSet, [key, state]) =
            (standard, held)
        {
            self.keep(StdTrait::Hash, *key, messages, span);
            self.keep(StdTrait::PartialEq, *key, messages, span);
            self.keep(StdTrait::BuildHasher, *state, messages, span);
        }
        if let (StdType::BTreeMap, [key, _]) | (StdType::BTreeSet, [key]) = (standard, held) {
            self.keep(StdTrait::Ord, *key, messages, span);
        }
        if let (StdType::BinaryHeap, [element]) = (standard, held) {
            self.keep(StdTrait::PartialOrd, *element, messages, span);
        }
        // A buffered writer is made again writing through its writer's record.
        if let (StdType::BufWriter | StdType::LineWriter, [inner]) = (standard, held) {
            self.keep(StdTrait::IoWrite, *inner, messages, span);
        }
        // What repeats or clones its items is made again cloning them, and what copies them
        // copying them; a cycle starts again by a clone of its source, each item of which clones.
        if let StdType::Iterated(StdIterator::Repeat | StdIterator::RepeatN | StdIterator::Cloned) =
            standard
        {
            self.keep_item(StdTrait::Clone, ty, messages, span);
        }
        if standard == StdType::Iterated(StdIterator::Copied) {
            self.keep_item(StdTrait::Copy, ty, messages, span);
        }
        if standard == StdType::Iterated(StdIterator::Cycle) {
            for source in held {
                self.keep_clones(*source, messages, span);
            }
        }
        held.iter()
            .find_map(|part| self.uncopied(*part, messages, span))
    }

    /// Whether `ty` is an iterator the runtime copies stepped: one that gives up or lends a
    /// collection's elements, steps through text or repeats a value, or an adapter of those.
    fn stepped_source(&self, ty: Ty<'tcx>) -> bool {
        let TyKind::Adt(adt, args) = ty.kind() else {
            return false;
        };
        match StdType::parse(&std_path(self.resolver.tcx, adt.did())) {
            Some(standard)
                if is_owning(standard) || is_lent(standard) || is_repeating(standard) =>
            {
                true
            }
            Some(StdType::HashMapIntoIter) => true,
            // A split by a function crosses with that function's codec, which only a split a
            // message holds as itself is handed.
            Some(StdType::StrSplit | StdType::Iterated(StdIterator::StrPieces)) => {
                args.types().all(|pattern| {
                    !matches!(
                        pattern.kind(),
                        TyKind::FnDef(..) | TyKind::FnPtr(..) | TyKind::Closure(..)
                    )
                })
            }
            Some(standard) if is_adapter(standard) => {
                args.types().all(|source| self.stepped_source(source))
            }
            Some(_) | None => false,
        }
    }

    /// Keeps the proof that what the iterator `ty` yields implements `trait_id`.
    fn keep_item(
        &self,
        trait_id: StdTrait,
        ty: Ty<'tcx>,
        messages: &mut Messages<'tcx>,
        span: Span,
    ) {
        if let Some(item) = self.resolver.iterator_item(ty) {
            self.keep(trait_id, item, messages, span);
        }
    }

    /// Keeps the proofs of `Clone` of what the stepped iterator `ty` yields, and of what each
    /// iterator it holds does: a clone of it clones each.
    fn keep_clones(&self, ty: Ty<'tcx>, messages: &mut Messages<'tcx>, span: Span) {
        self.keep_item(StdTrait::Clone, ty, messages, span);
        let TyKind::Adt(adt, args) = ty.kind() else {
            return;
        };
        if StdType::parse(&std_path(self.resolver.tcx, adt.did())).is_some_and(is_adapter) {
            for source in args.types() {
                self.keep_clones(source, messages, span);
            }
        }
    }

    /// Keeps the proof that `ty` implements `trait_id`, once. A collection whose keys have no
    /// such impl was never given one, so it holds none and its record is never asked for.
    fn keep(&self, trait_id: StdTrait, ty: Ty<'tcx>, messages: &mut Messages<'tcx>, span: Span) {
        if messages
            .proved
            .iter()
            .any(|(proved, of)| *proved == trait_id && *of == ty)
        {
            return;
        }
        messages.proved.push((trait_id, ty));
        messages.proofs.extend(self.try_prove(trait_id, ty, span));
    }
}
