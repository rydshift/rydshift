//! What an item would be as an island, read off its declaration: how each value it takes and
//! gives crosses, and where its export is written.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{FloatTy, GenericParamDefKind, IntTy, Ty, TyCtxt, TyKind, UintTy};
use rydshift_ir::backend::IslandMemory;
use rydshift_ir::island::classification::Candidate;
use rydshift_ir::island::classification::crossing::{Access, Borrowed, Crossing, Lend};
use rydshift_ir::island::classification::handles::HandleType;
use rydshift_ir::island::classification::records::{Record, Ways};
use rydshift_ir::island::classification::refusals::{CannotCross, Uncrossed, Why};
use rydshift_ir::island::home::{DirectParam, Scalar};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{FloatType, IntType};

use super::home::home;
use crate::resolve::Resolver;
use crate::resolve::paths::std_path;
use normalized::normalized;

mod constructor;
mod given;
mod normalized;
pub(super) mod records;

/// How many fields the longest tuple the codec knows has.
const LONGEST_TUPLE: usize = 8;

/// The type as one value of the machine, when it is one. A 128-bit integer is two.
fn scalar(ty: Ty<'_>) -> Option<Scalar> {
    Some(match ty.kind() {
        TyKind::Bool => Scalar::Bool,
        TyKind::Char => Scalar::Char,
        TyKind::Int(IntTy::I8) => Scalar::Int(IntType::I8),
        TyKind::Int(IntTy::I16) => Scalar::Int(IntType::I16),
        TyKind::Int(IntTy::I32) => Scalar::Int(IntType::I32),
        TyKind::Int(IntTy::I64) => Scalar::Int(IntType::I64),
        TyKind::Int(IntTy::Isize) => Scalar::Int(IntType::Isize),
        TyKind::Uint(UintTy::U8) => Scalar::Int(IntType::U8),
        TyKind::Uint(UintTy::U16) => Scalar::Int(IntType::U16),
        TyKind::Uint(UintTy::U32) => Scalar::Int(IntType::U32),
        TyKind::Uint(UintTy::U64) => Scalar::Int(IntType::U64),
        TyKind::Uint(UintTy::Usize) => Scalar::Int(IntType::Usize),
        TyKind::Float(FloatTy::F32) => Scalar::Float(FloatType::F32),
        TyKind::Float(FloatTy::F64) => Scalar::Float(FloatType::F64),
        _ => return None,
    })
}

/// How the export takes a parameter of type `ty` as itself, when it can: a slice of values of
/// the machine, or text, only where the island shares the program's memory.
fn direct_param(ty: Ty<'_>, memory: Option<IslandMemory>) -> Option<DirectParam> {
    if let Some(scalar) = scalar(ty) {
        return Some(DirectParam::Scalar(scalar));
    }
    match memory {
        Some(IslandMemory::Shared) => {}
        Some(IslandMemory::Apart) | None => return None,
    }
    let TyKind::Ref(_, borrowed, mutability) = ty.kind() else {
        return None;
    };
    match borrowed.kind() {
        TyKind::Str if !mutability.is_mut() => Some(DirectParam::Text),
        TyKind::Slice(element) => {
            let element = scalar(*element)?;
            Some(if mutability.is_mut() {
                DirectParam::SliceMut(element)
            } else {
                DirectParam::Slice(element)
            })
        }
        _ => None,
    }
}

/// Whether `def`, or anything it is declared in, takes a type or a constant as a parameter.
pub(super) fn is_generic(tcx: TyCtxt<'_>, def: LocalDefId) -> bool {
    let mut generics = Some(tcx.generics_of(def));
    while let Some(current) = generics {
        if current
            .own_params
            .iter()
            .any(|param| !matches!(param.kind, GenericParamDefKind::Lifetime))
        {
            return true;
        }
        generics = current.parent.map(|parent| tcx.generics_of(parent));
    }
    false
}

/// The path of the allocator a box or a vector has when none is named.
const GLOBAL_ALLOCATOR: &str = "alloc::alloc::Global";

pub(super) fn is_global_allocator(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    matches!(ty.kind(), TyKind::Adt(adt, _) if std_path(tcx, adt.did()) == GLOBAL_ALLOCATOR)
}

/// Whether values of `ty` are compared by the standard library alone, with no code of the
/// program that a comparison made where the program makes none could be seen to call.
fn compared_plainly<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
    match ty.kind() {
        TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) => true,
        TyKind::Tuple(fields) => fields.iter().all(|field| compared_plainly(tcx, field)),
        TyKind::Array(element, _) => compared_plainly(tcx, *element),
        TyKind::Adt(adt, arguments) if !adt.did().is_local() => {
            match StdType::parse(&std_path(tcx, adt.did())) {
                Some(StdType::String) => true,
                Some(StdType::Option | StdType::Box | StdType::Vec) => {
                    arguments.types().all(|argument| {
                        is_global_allocator(tcx, argument) || compared_plainly(tcx, argument)
                    })
                }
                _ => false,
            }
        }
        _ => false,
    }
}

/// Whether `ty` is borrowed text of the operating system, an `OsStr` or a `Path`, which crosses
/// as its bytes.
fn os_text<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
    matches!(ty.kind(), TyKind::Adt(adt, _) if matches!(
        StdType::parse(&std_path(tcx, adt.did())),
        Some(StdType::Path(PathType::OsStr | PathType::Path))
    ))
}

/// Whether `ty` is a reference, has one in it, or is generic over a lifetime, whose fields may
/// borrow for it.
fn borrows(ty: Ty<'_>) -> bool {
    ty.walk().any(|part| {
        part.as_region().is_some()
            || part
                .as_type()
                .is_some_and(|part| matches!(part.kind(), TyKind::Ref(..)))
    })
}

/// What is learned of one signature while its types are walked.
#[derive(Default)]
struct Walked {
    pointer_sized: Option<String>,
    records: BTreeSet<SymbolId>,
    handles: BTreeSet<SymbolId>,
}

/// Why a type does not cross, before it is known what it is a part of.
struct Refused {
    ty: String,
    why: Option<Why>,
    seed: Option<SymbolId>,
}

impl Refused {
    fn of(ty: Ty<'_>, why: Option<Why>) -> Self {
        Refused {
            ty: ty.to_string(),
            why,
            seed: None,
        }
    }

    /// The refusal as one of a value of `seed`, a type a handle could hold, which is outside
    /// any such type the refusal was already met in.
    fn seeding(self, seed: Option<SymbolId>) -> Self {
        Refused {
            seed: seed.or(self.seed),
            ..self
        }
    }

    /// The refusal as one of `whole`, which is what was asked to cross.
    fn within(self, whole: Ty<'_>) -> Uncrossed {
        let whole = whole.to_string();
        Uncrossed {
            within: (whole != self.ty).then_some(whole),
            ty: self.ty,
            why: self.why,
            seed: self.seed,
        }
    }
}

/// Reads candidates off declarations, and keeps the structs and enums their values are made
/// of.
pub(super) struct Crosser<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    /// The files that are the source of more than one module.
    shared: &'r BTreeSet<PathBuf>,
    /// The types whose values stay in an island, and are held by handles.
    handles: &'r BTreeMap<SymbolId, Result<HandleType, Why>>,
    /// Whether the build's islands share the program's memory, where it has them.
    memory: Option<IslandMemory>,
    pub(super) records: BTreeMap<SymbolId, Record>,
    /// The structs and enums whose fields are being walked, outermost first.
    walking: Vec<DefId>,
}

impl<'r, 'tcx> Crosser<'r, 'tcx> {
    /// Whether the values of `adt` may stay in the island, held by handles.
    pub(super) fn may_keep(&self, adt: SymbolId) -> bool {
        matches!(self.handles.get(&adt), Some(Ok(_)))
    }

    pub(super) fn new(
        resolver: &'r Resolver<'tcx>,
        shared: &'r BTreeSet<PathBuf>,
        handles: &'r BTreeMap<SymbolId, Result<HandleType, Why>>,
        memory: Option<IslandMemory>,
    ) -> Self {
        Crosser {
            resolver,
            shared,
            handles,
            memory,
            records: BTreeMap::new(),
            walking: Vec::new(),
        }
    }

    fn tcx(&self) -> TyCtxt<'tcx> {
        self.resolver.tcx
    }

    /// The type of the standard library `ty` is, when it is one.
    fn std_type(&self, ty: Ty<'tcx>) -> Option<StdType> {
        match ty.kind() {
            TyKind::Adt(adt, _) if !adt.did().is_local() => {
                StdType::parse(&std_path(self.tcx(), adt.did()))
            }
            _ => None,
        }
    }

    /// Checks that a value of type `ty` crosses as bytes `ways`, by itself and not borrowed:
    /// lent to the island, given back, or both.
    fn value(&mut self, ty: Ty<'tcx>, walked: &mut Walked, ways: Ways) -> Result<(), Refused> {
        let tcx = self.tcx();
        if let Some(handle) = self.handle(ty, &mut Walked::default()) {
            handle?;
            return Err(Refused::of(ty, Some(Why::Held)));
        }
        match ty.kind() {
            TyKind::Int(IntTy::Isize) | TyKind::Uint(UintTy::Usize) => {
                walked.pointer_sized.get_or_insert_with(|| ty.to_string());
                Ok(())
            }
            TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) => {
                Ok(())
            }
            TyKind::Tuple(fields) if fields.len() > LONGEST_TUPLE => {
                Err(Refused::of(ty, Some(Why::LongTuple)))
            }
            TyKind::Tuple(fields) => fields
                .iter()
                .try_for_each(|field| self.value(field, walked, ways)),
            TyKind::Array(element, length) => {
                if length.try_to_target_usize(tcx).is_none() {
                    return Err(Refused::of(ty, Some(Why::UnknownLength)));
                }
                self.value(*element, walked, ways)
            }
            TyKind::Adt(adt, arguments) if adt.did().is_local() => {
                self.record(ty, *adt, arguments, walked, ways)
            }
            TyKind::Adt(adt, arguments) => {
                // How many of the type's arguments are values it holds. A box and a vector
                // also name what makes room for them, which must be the one the codec's own
                // boxes and vectors have.
                let standard = StdType::parse(&std_path(tcx, adt.did()));
                let (held, allocated) = match standard {
                    Some(
                        StdType::String
                        | StdType::FmtError
                        | StdType::Path(PathType::OsString | PathType::PathBuf),
                    ) => (0, false),
                    Some(StdType::Option | StdType::Range) => (1, false),
                    Some(StdType::Result) => (2, false),
                    Some(StdType::Vec | StdType::Box | StdType::BTreeSet) => (1, true),
                    Some(StdType::BTreeMap) => (2, true),
                    // A linked crate's own type crosses field by field.
                    None => return self.record(ty, *adt, arguments, walked, ways),
                    Some(_) => return Err(Refused::of(ty, None)),
                };
                // An ordered collection is rebuilt on the other side by comparing its keys.
                if matches!(standard, Some(StdType::BTreeMap | StdType::BTreeSet))
                    && let Some(key) = arguments.types().next()
                    && !compared_plainly(tcx, key)
                {
                    return Err(Refused::of(key, Some(Why::ComparedKey)));
                }
                let allocator = arguments.types().nth(held).filter(|_| allocated);
                if allocator.is_some_and(|allocator| !is_global_allocator(tcx, allocator)) {
                    return Err(Refused::of(ty, None));
                }
                arguments
                    .types()
                    .take(held)
                    .try_for_each(|argument| match argument.kind() {
                        // A box holds text or a slice as their bytes, with no room beyond them.
                        TyKind::Str if standard == Some(StdType::Box) => Ok(()),
                        TyKind::Slice(element) if standard == Some(StdType::Box) => {
                            self.value(*element, walked, ways)
                        }
                        _ => self.value(argument, walked, ways),
                    })
            }
            _ => Err(Refused::of(ty, None)),
        }
    }

    /// Checks that a value of type `ty` is one an export can lend: a shared reference, or
    /// references and numbers under options, tuples, structs and enums.
    fn lent(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        let tcx = self.tcx();
        match ty.kind() {
            TyKind::Ref(_, _, mutability) if mutability.is_mut() => Err(Refused::of(ty, None)),
            TyKind::Ref(_, borrowed, _) => match borrowed.kind() {
                TyKind::Str => Ok(()),
                TyKind::Slice(element) => self.value(*element, walked, Ways::Lent),
                _ if os_text(tcx, *borrowed) => Ok(()),
                _ => self.value(*borrowed, walked, Ways::Lent),
            },
            TyKind::Bool | TyKind::Char | TyKind::Int(_) | TyKind::Uint(_) | TyKind::Float(_) => {
                self.value(ty, walked, Ways::Lent)
            }
            TyKind::Tuple(fields) if fields.len() > LONGEST_TUPLE => {
                Err(Refused::of(ty, Some(Why::LongTuple)))
            }
            TyKind::Tuple(fields) => fields.iter().try_for_each(|field| self.lent(field, walked)),
            TyKind::Adt(adt, arguments)
                if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::Option) =>
            {
                arguments
                    .types()
                    .try_for_each(|argument| self.lent(argument, walked))
            }
            // A struct or an enum that borrows is lent field by field.
            TyKind::Adt(adt, arguments) if borrows(ty) => {
                self.borrowing_record(ty, *adt, arguments, walked, Ways::Lent)
            }
            _ if borrows(ty) => Err(Refused::of(ty, None)),
            _ => Err(Refused::of(ty, Some(Why::OwnedInBorrow))),
        }
    }

    /// How an export hands the function a parameter of type `ty`.
    fn lend(&mut self, ty: Ty<'tcx>, walked: &mut Walked) -> Result<Lend, Refused> {
        let (held, access) = match ty.kind() {
            TyKind::Ref(_, borrowed, mutability) if mutability.is_mut() => {
                (*borrowed, Access::Mutable)
            }
            TyKind::Ref(_, borrowed, _) => (*borrowed, Access::Shared),
            _ => (ty, Access::Moved),
        };
        // A value the island keeps is lent from where it is kept, for as long as the program
        // holds it: for the rest of its run, where it borrows for that long.
        if let Some(handle) = self.handle(held, walked) {
            // A value of a `Copy` type the island keeps is copied out, not given up.
            let access = if access == Access::Moved && self.copied(held) {
                Access::Copied
            } else {
                access
            };
            return handle.map(|()| Lend::Handle(access));
        }
        // A slice of values the island keeps is lent where its elements are.
        if let TyKind::Slice(element) = held.kind()
            && let Some(handle) = self.handle(*element, walked)
        {
            let borrowed = match access {
                Access::Mutable => Borrowed::Mutable,
                Access::Shared | Access::Moved | Access::Copied => Borrowed::Shared,
            };
            return handle.map(|()| Lend::Elements(borrowed));
        }
        // The export holds anything else it lends for the call, and no longer.
        if ty
            .walk()
            .filter_map(|part| part.as_region())
            .any(|region| region.is_static())
        {
            return Err(Refused::of(ty, Some(Why::Static)));
        }
        if access == Access::Mutable && self.std_type(held) == Some(StdType::Formatter) {
            return Ok(Lend::Formatter);
        }
        if let TyKind::Ref(_, borrowed, mutability) = ty.kind()
            && mutability.is_mut()
        {
            return match borrowed.kind() {
                // Text is changed in place only by what knows its bytes. What is changed is
                // written back.
                TyKind::Str => Err(Refused::of(ty, None)),
                TyKind::Slice(element) => self.value(*element, walked, Ways::Both),
                _ => self.value(*borrowed, walked, Ways::Both),
            }
            .map(|()| Lend::Changed);
        }
        if borrows(ty) {
            self.lent(ty, walked).map(|()| Lend::Lent)
        } else {
            self.value(ty, walked, Ways::Lent).map(|()| Lend::Owned)
        }
    }

    /// What `def` is when it is reached through an export, or why it cannot be.
    pub(super) fn candidate(&mut self, def: LocalDefId) -> Result<Candidate, CannotCross> {
        let tcx = self.tcx();
        match tcx.def_kind(def) {
            DefKind::Fn => {}
            // A method of an impl is a function of its own. One a trait provides is every
            // implementing type's, and is none of them until it is called.
            DefKind::AssocFn
                if matches!(tcx.def_kind(tcx.local_parent(def)), DefKind::Impl { .. }) => {}
            DefKind::AssocFn => return Err(CannotCross::ProvidedMethod),
            _ => return Err(CannotCross::NotAFunction),
        }
        if is_generic(tcx, def) {
            return Err(CannotCross::Generic);
        }
        if tcx.asyncness(def).is_async() {
            return Err(CannotCross::Async);
        }
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def).instantiate_identity().skip_normalization(),
        );
        let inputs: Vec<Ty<'tcx>> = signature
            .inputs()
            .iter()
            .map(|input| normalized(tcx, def, *input))
            .collect();
        let output = normalized(tcx, def, signature.output());
        let idents = tcx.fn_arg_idents(def);
        // A parameter that is taken apart, or not named at all, has no name of its own.
        let names: Vec<String> = (0..signature.inputs().len())
            .map(|index| {
                idents.get(index).copied().flatten().map_or_else(
                    || format!("argument{index}"),
                    |ident| ident.name.to_string(),
                )
            })
            .collect();
        let mut walked = Walked::default();
        let mut lends = Vec::new();
        for (input, name) in inputs.iter().zip(&names) {
            let lend =
                self.lend(*input, &mut walked)
                    .map_err(|refused| CannotCross::Parameter {
                        name: name.clone(),
                        ty: refused.within(*input),
                    })?;
            lends.push(lend);
        }
        let given = self
            .given(output, &mut walked)
            .map_err(|refused| CannotCross::Output {
                ty: refused.within(output),
            })?;
        self.borrows_lent(def, &lends)
            .map_err(|refused| CannotCross::Output {
                ty: refused.within(output),
            })?;
        let direct: Option<Vec<DirectParam>> = inputs
            .iter()
            .map(|input| direct_param(*input, self.memory))
            .collect();
        let direct_output = if output.is_unit() {
            Some(None)
        } else {
            scalar(output).map(Some)
        };
        // A function with any value that crosses as bytes crosses entirely as bytes, its slices
        // too: the export reads its arguments from one buffer.
        let crossing = match (direct, direct_output) {
            (Some(params), Some(output)) => Crossing::Direct { params, output },
            _ => Crossing::Bytes {
                params: lends,
                output: given,
            },
        };
        Ok(Candidate {
            names,
            crossing,
            home: home(tcx, def, self.shared)?,
            pointer_sized: walked.pointer_sized,
            records: walked.records,
            handles: walked.handles,
        })
    }
}
