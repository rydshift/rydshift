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
use crate::resolve::paths::{is_erased_runtime_type, std_path};
use crate::resolve::selection::reveal_opaque;
use crate::resolve::types::closure::upvars;
use parts::{Held, Parts, parts};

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
    /// borrow that may change it, a suspended coroutine, what holds a lock or a thread, a
    /// channel's end, a value held in this side's island or by the platform. The other side has
    /// no copy of it.
    Place(Ty<'tcx>),
    /// A type the type parameters around the spawn choose.
    Chosen(Ty<'tcx>),
    /// A type no translated crate declares and the standard library's definitions do not name,
    /// whose parts are unknown.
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
            "rydshift: a worker's messages cross as copies, and `{part}` is a type of no translated crate, whose parts no copy can be written of{whole}"
        ),
    }
}

impl<'tcx> MessageCx<'_, 'tcx> {
    fn ty(&self, ty: Ty<'tcx>, span: Span) -> Type {
        let _declaration = self.resolver.declaring(self.owner);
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
        self.resolver.messages_walked.set(true);
        if self.resolver.messages_owner.get().is_none() {
            self.resolver.messages_owner.set(self.owner.as_local());
        }
        // A type an opaque return names crosses as the type it is: a call outside the function
        // that defines it records it as rigid, which normalizing leaves as it is.
        let ty = reveal_opaque(tcx, ty);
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
                // An iterator of the standard library is named as type resolution names it.
                match StdType::parse(&path)
                    .or_else(|| StdIterator::parse(&path).map(StdType::Iterated))
                {
                    Some(standard) => self.standard_uncopied(standard, ty, args, messages, span),
                    None => self.adt_uncopied(adt.did(), ty, args, messages, span),
                }
            }
            // A closure is code both sides load, and crosses as what it captured: a capture by
            // a shared borrow as a copy of what it borrows.
            TyKind::Closure(closure, args) | TyKind::CoroutineClosure(closure, args) => {
                self.resolver
                    .record_crossing_closure(*closure, Some(self.owner));
                upvars(ty, args)
                    .into_iter()
                    .find_map(|capture| self.uncopied(capture, messages, span))
            }
            TyKind::Foreign(_)
            | TyKind::RawPtr(..)
            | TyKind::Ref(_, _, ty::Mutability::Mut)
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
        // An allocator holds nothing and stands for nothing translated.
        let tcx = self.resolver.tcx;
        let types: Vec<Ty<'tcx>> = args
            .types()
            .filter(|argument| !is_erased_runtime_type(tcx, *argument))
            .collect();
        let flattened: Vec<Ty<'tcx>>;
        let held = match parts(standard) {
            Parts::Own => return None,
            Parts::Place => return Some(Uncopied::Place(ty)),
            Parts::Unnamed => return Some(Uncopied::Unwritten(ty)),
            Parts::Held(Held::All) => types.as_slice(),
            Parts::Held(Held::First(count)) => types.get(..count).unwrap_or_default(),
            // What a flattening adapter holds of the iterable each item is is the iterator made
            // of it.
            Parts::Held(Held::Flattening) => {
                let inner = self.flattened_inner(standard, &types);
                let Some(inner) = inner else {
                    return Some(Uncopied::Unwritten(ty));
                };
                flattened = match (standard, types.as_slice()) {
                    (StdType::Iterated(StdIterator::FlatMap), [source, _, function]) => {
                        vec![*source, *function, inner]
                    }
                    (_, [source, ..]) => vec![*source, inner],
                    (_, []) => return Some(Uncopied::Unwritten(ty)),
                };
                flattened.as_slice()
            }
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
        // A set operation finds what it has left of one set in the other by their elements'
        // records.
        if let (
            StdType::Iterated(
                StdIterator::HashSetDifference
                | StdIterator::HashSetIntersection
                | StdIterator::HashSetUnion
                | StdIterator::HashSetSymmetricDifference,
            ),
            [element, state],
        ) = (standard, held)
        {
            self.keep(StdTrait::Hash, *element, messages, span);
            self.keep(StdTrait::PartialEq, *element, messages, span);
            self.keep(StdTrait::BuildHasher, *state, messages, span);
        }
        if let (
            StdType::Iterated(
                StdIterator::BTreeSetDifference
                | StdIterator::BTreeSetIntersection
                | StdIterator::BTreeSetUnion
                | StdIterator::BTreeSetSymmetricDifference,
            ),
            [element],
        ) = (standard, held)
        {
            self.keep(StdTrait::Ord, *element, messages, span);
        }
        // A flattening adapter is made again turning each item into an iterator as its
        // `IntoIterator` does.
        if let StdType::Iterated(StdIterator::Flatten | StdIterator::FlatMap) = standard {
            let iterable = if standard == StdType::Iterated(StdIterator::FlatMap) {
                types.get(1).copied()
            } else {
                types
                    .first()
                    .and_then(|source| self.resolver.iterator_item(*source))
            };
            if let Some(iterable) = iterable {
                self.keep(StdTrait::IntoIterator, iterable, messages, span);
            }
        }
        // A reader's iterator is made again reading through its reader's record.
        if let (StdType::Iterated(StdIterator::IoBytes), [reader]) = (standard, held) {
            self.keep(StdTrait::IoRead, *reader, messages, span);
        }
        if let (StdType::Iterated(StdIterator::IoLines | StdIterator::IoSplit), [reader]) =
            (standard, held)
        {
            self.keep(StdTrait::BufRead, *reader, messages, span);
        }
        // An iterator of the program's that an adapter holds is made again stepping through its
        // records, as the adapter stepped it.
        if matches!(standard, StdType::Iterated(_) | StdType::Peekable) {
            for part in held {
                if self.is_program_iterator(*part) {
                    self.keep(StdTrait::Iterator, *part, messages, span);
                    self.keep(StdTrait::DoubleEndedIterator, *part, messages, span);
                    self.keep(StdTrait::ExactSizeIterator, *part, messages, span);
                }
            }
        }
        held.iter()
            .find_map(|part| self.uncopied(*part, messages, span))
    }

    /// Whether `ty` is an iterator of a translated crate's, which the runtime steps through its
    /// record.
    fn is_program_iterator(&self, ty: Ty<'tcx>) -> bool {
        matches!(ty.kind(), TyKind::Adt(adt, _) if self.resolver.is_user(adt.did()))
            && self.resolver.iterator_item(ty).is_some()
    }

    /// The iterator a flattening adapter makes of each item: of `FlatMap<I, U, F>`'s `U`, and of
    /// `Flatten<I>`'s item.
    fn flattened_inner(&self, standard: StdType, types: &[Ty<'tcx>]) -> Option<Ty<'tcx>> {
        let iterable = if standard == StdType::Iterated(StdIterator::FlatMap) {
            *types.get(1)?
        } else {
            self.resolver.iterator_item(*types.first()?)?
        };
        self.resolver.made_iterator(iterable)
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

    /// Keeps the proofs of `Clone` of what the iterator `ty` yields and of `ty` itself, and of
    /// what each part a standard iterator holds is: a clone of it clones each.
    fn keep_clones(&self, ty: Ty<'tcx>, messages: &mut Messages<'tcx>, span: Span) {
        self.keep_item(StdTrait::Clone, ty, messages, span);
        self.keep(StdTrait::Clone, ty, messages, span);
        let TyKind::Adt(adt, args) = ty.kind() else {
            return;
        };
        if matches!(
            StdType::parse(&std_path(self.resolver.tcx, adt.did())),
            Some(StdType::Iterated(_) | StdType::Peekable)
        ) {
            for part in args.types() {
                self.keep_clones(part, messages, span);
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
