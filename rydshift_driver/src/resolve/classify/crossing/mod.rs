//! What an item would be as an island, read off its declaration: how each value it takes and
//! gives crosses, and where its export is written.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{
    FloatTy, GenericParamDefKind, IntTy, Ty, TyCtxt, TyKind, TypingEnv, UintTy,
};
use rydshift_ir::backend::{IslandCrossing, IslandMemory};
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::island::classification::handles::HandleType;
use rydshift_ir::island::classification::records::{Record, RecordKey, Ways, Writer};
use rydshift_ir::island::classification::refusals::{Uncrossed, Why};
use rydshift_ir::island::home::{DirectParam, Scalar};
use rydshift_ir::island::shim::LONGEST_TUPLE;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{FloatType, IntType};

use crate::resolve::Resolver;
use crate::resolve::paths::std_path;
use lending::Behind;
use lived::run_lived;
use normalized::normalized;

mod candidate;
mod cells;
mod constructor;
mod given;
mod instances;
mod kept_lent;
mod lending;
mod lived;
mod normalized;
mod parts;
mod payloads;
pub(in crate::resolve) mod proxies;
pub(super) mod records;
mod shared;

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
fn direct_param(ty: Ty<'_>, crossing: Option<IslandCrossing>) -> Option<DirectParam> {
    if let Some(scalar) = scalar(ty) {
        return Some(DirectParam::Scalar(scalar));
    }
    match crossing.map(|crossing| crossing.memory) {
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

/// Whether the values of `def`, a struct, enum or union, could stay in the island held by
/// handles: one generic over no type or constant, or over types only, each with a default, of
/// which no field holds a value and no destructor of its own reads anything, as clap's
/// `Error<F>` names its formatter by a marker alone. Its values are laid out and dropped alike
/// whatever those types are, so each export names it at its defaults.
pub(super) fn holds_values(tcx: TyCtxt<'_>, def: LocalDefId) -> bool {
    if !is_generic(tcx, def) {
        return true;
    }
    let generics = tcx.generics_of(def);
    generics.parent.is_none()
        && generics.own_params.iter().all(|param| {
            matches!(
                param.kind,
                GenericParamDefKind::Lifetime
                    | GenericParamDefKind::Type {
                        has_default: true,
                        ..
                    }
            )
        })
        && records::named::read_parameters(tcx, def.to_def_id()).is_empty()
        && tcx.adt_destructor(def).is_none()
}

/// The path of the allocator a box or a vector has when none is named.
const GLOBAL_ALLOCATOR: &str = "alloc::alloc::Global";

pub(super) fn is_global_allocator(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    matches!(ty.kind(), TyKind::Adt(adt, _) if std_path(tcx, adt.did()) == GLOBAL_ALLOCATOR)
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
/// borrow for it. What a marker names, no value holds.
pub(super) fn borrows(ty: Ty<'_>) -> bool {
    let mut parts = ty.walk();
    while let Some(part) = parts.next() {
        match part.as_type() {
            Some(part) if is_marker(part) => parts.skip_current_subtree(),
            Some(part) if matches!(part.kind(), TyKind::Ref(..)) => return true,
            Some(_) => {}
            None if part.as_region().is_some() => return true,
            None => {}
        }
    }
    false
}

/// Whether `ty` is `PhantomData`, which holds no value of what it names.
pub(super) fn is_marker(ty: Ty<'_>) -> bool {
    matches!(ty.kind(), TyKind::Adt(adt, _) if adt.is_phantom_data())
}

/// What is learned of one signature while its types are walked.
#[derive(Default)]
struct Walked {
    pointer_sized: Option<String>,
    records: BTreeSet<RecordKey>,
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
    /// The crate's structs and enums the address of a value of may be read.
    addressed: &'r BTreeSet<SymbolId>,
    /// What of the build's islands decides what crosses to them, where it has them.
    crossing: Option<IslandCrossing>,
    pub(super) records: BTreeMap<RecordKey, Record>,
    /// The lengths of the tuples that cross that are longer than the codec's own, each of which
    /// the codec is then written with.
    pub(super) tuples: BTreeSet<usize>,
    /// The structs and enums whose fields are being walked, outermost first, each with the ways
    /// it is walked for.
    walking: Vec<(RecordKey, Ways)>,
    /// The linked crates whose types hold a value of each of the crate's.
    relays: BTreeMap<RecordKey, BTreeSet<String>>,
    /// The crate whose codec writes the values being walked.
    writer: Writer,
    /// For each record whose fields are being walked, outermost first, the records its fields
    /// reach.
    using: Vec<BTreeSet<RecordKey>>,
    /// The crate's types an `io::Error` holds as its payload that cross as their values, by
    /// rustc's identity of each.
    pub(super) payloads: BTreeMap<SymbolId, TypeIdentity>,
    /// The crate's types that may be the payload of an `io::Error`, found the first time one
    /// crosses.
    payload_types: Option<Vec<Ty<'tcx>>>,
    /// Where the value being walked is.
    behind: Behind,
    /// The structs and enums met that hold what borrows for as long as the program runs.
    lasting_records: Vec<DefId>,
    /// How many of the structs and enums whose fields are being walked a handle could hold whole,
    /// where none was asked to: their cells then change where they are.
    keepable: usize,
    /// Whether the value being walked is what a cell holds, which nothing lends.
    celled: bool,
    /// The generic function whose proxies are being classified, which finds the families of
    /// island values its proxies' methods hand the program.
    finding: Option<SymbolId>,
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
        addressed: &'r BTreeSet<SymbolId>,
        crossing: Option<IslandCrossing>,
    ) -> Self {
        Crosser {
            resolver,
            shared,
            handles,
            addressed,
            crossing,
            records: BTreeMap::new(),
            tuples: BTreeSet::new(),
            walking: Vec::new(),
            relays: BTreeMap::new(),
            writer: Writer::Own,
            using: Vec::new(),
            payloads: BTreeMap::new(),
            payload_types: None,
            behind: Behind::Owned,
            lasting_records: Vec::new(),
            keepable: 0,
            celled: false,
            finding: None,
        }
    }

    /// Refuses a reference of type `ty` to `borrowed` where the crate may read the address of a
    /// value of it: a copy crossing in its place is at another address than the value Rust
    /// refers to, so a type a handle could hold keeps its values in the island.
    fn addressed(&self, ty: Ty<'tcx>, borrowed: Ty<'tcx>) -> Result<(), Refused> {
        let TyKind::Adt(adt, _) = borrowed.kind() else {
            return Ok(());
        };
        match self.resolver.symbol_of(adt.did()) {
            Some(symbol) if self.addressed.contains(&symbol) => {
                Err(Refused::of(ty, Some(Why::Addressed)).seeding(self.holdable(*adt)))
            }
            Some(_) | None => Ok(()),
        }
    }

    /// Has the codec of a tuple of `length` fields be written, where it is longer than any the
    /// codec holds.
    fn tuple(&mut self, length: usize) {
        if length > LONGEST_TUPLE {
            self.tuples.insert(length);
        }
    }

    fn tcx(&self) -> TyCtxt<'tcx> {
        self.resolver.tcx
    }

    /// The type of the standard library `ty` is, when it is one.
    fn std_type(&self, ty: Ty<'tcx>) -> Option<StdType> {
        std_type_of(self.tcx(), ty)
    }

    /// Checks that a value of type `ty` crosses as bytes `ways`, by itself and not borrowed:
    /// lent to the island, given back, or both.
    fn value(&mut self, ty: Ty<'tcx>, walked: &mut Walked, ways: Ways) -> Result<(), Refused> {
        let tcx = self.tcx();
        if self.handle(ty, &mut Walked::default()) {
            return match (self.behind, ty.kind()) {
                (Behind::Shared, TyKind::Adt(adt, _)) => self.kept_copy(ty, *adt, walked),
                // What holds it moves it through its codec, which names its size, or shows where
                // it is in what a reference given back refers to.
                (Behind::Moved | Behind::Shown, TyKind::Adt(adt, _))
                    if ty.is_sized(tcx, TypingEnv::fully_monomorphized()) =>
                {
                    self.kept_codec(ty, *adt, walked)
                }
                (Behind::Owned | Behind::Shown | Behind::Shared | Behind::Moved, _) => {
                    Err(Refused::of(ty, Some(Why::Held)))
                }
            };
        }
        match ty.kind() {
            TyKind::Int(IntTy::Isize) | TyKind::Uint(UintTy::Usize) => {
                walked.pointer_sized.get_or_insert_with(|| ty.to_string());
                Ok(())
            }
            TyKind::Bool
            | TyKind::Char
            | TyKind::Int(_)
            | TyKind::Uint(_)
            | TyKind::Float(_)
            | TyKind::Never => Ok(()),
            TyKind::Tuple(fields) => {
                self.tuple(fields.len());
                fields
                    .iter()
                    .try_for_each(|field| self.value(field, walked, ways))
            }
            TyKind::Array(element, length) => {
                if length.try_to_target_usize(tcx).is_none() {
                    return Err(Refused::of(ty, Some(Why::UnknownLength)));
                }
                self.value(*element, walked, ways)
            }
            // Text that lives for the rest of the run is kept once for each text read, and so
            // is a list of such texts.
            TyKind::Ref(..) if run_lived(ty) => Ok(()),
            TyKind::Ref(_, borrowed, mutability) if self.celled && !mutability.is_mut() => {
                self.borrowed_in_cell(ty, *borrowed, walked)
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
                    // Given back, what these hold is moved out by what gives the value they are
                    // part of; given back by reference, an error's payload stays where it is.
                    Some(StdType::IoError) => {
                        self.payloads_crossing(walked);
                        (0, false)
                    }
                    Some(
                        StdType::FromUtf8Error
                        | StdType::Ordering
                        | StdType::ExitCode
                        | StdType::Duration
                        | StdType::IpAddr
                        | StdType::Ipv4Addr
                        | StdType::Ipv6Addr
                        | StdType::SocketAddr
                        | StdType::SocketAddrV4
                        | StdType::SocketAddrV6,
                    ) => (0, false),
                    // A marker holds no value of the type it names, so it crosses as nothing.
                    Some(StdType::PhantomData) => return Ok(()),
                    // A number that is never zero crosses as its integer, read back as one.
                    Some(
                        StdType::Option
                        | StdType::Range
                        | StdType::RangeInclusive
                        | StdType::RangeFrom
                        | StdType::RangeTo
                        | StdType::RangeToInclusive
                        | StdType::Bound
                        | StdType::Reverse
                        | StdType::Wrapping
                        | StdType::Saturating
                        | StdType::NonZero,
                    ) => (1, false),
                    Some(StdType::Result | StdType::ControlFlow) => (2, false),
                    Some(
                        StdType::Vec
                        | StdType::Box
                        | StdType::BTreeSet
                        | StdType::VecDeque
                        | StdType::LinkedList
                        | StdType::BinaryHeap,
                    ) => (1, true),
                    Some(StdType::BTreeMap) => (2, true),
                    Some(StdType::Rc | StdType::Weak) => {
                        return self.shared(ty, arguments, walked);
                    }
                    Some(StdType::Cell | StdType::RefCell) => {
                        return self.cell(ty, arguments, walked);
                    }
                    // Beside what it holds, its hasher crosses.
                    Some(StdType::HashMap) => (3, true),
                    Some(StdType::HashSet) => (2, true),
                    // The state crosses as its keys, which an island's state hands over, and one
                    // that makes each hasher with `Default` holds nothing.
                    Some(
                        StdType::RandomState | StdType::BuildHasherDefault | StdType::RangeFull,
                    ) => {
                        return Ok(());
                    }
                    // A linked crate's own type crosses field by field.
                    None => return self.record(ty, *adt, arguments, walked, ways),
                    Some(_) => return Err(Refused::of(ty, None)),
                };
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
}

/// The type of the standard library `ty` is, when it is one.
pub(in crate::resolve) fn std_type_of(tcx: TyCtxt<'_>, ty: Ty<'_>) -> Option<StdType> {
    match ty.kind() {
        TyKind::Adt(adt, _) if !adt.did().is_local() => StdType::parse(&std_path(tcx, adt.did())),
        _ => None,
    }
}

/// Whether `ty` is `fmt::Result`, which a method that writes to a formatter answers.
pub(in crate::resolve) fn is_fmt_result(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    match ty.kind() {
        TyKind::Adt(adt, arguments)
            if tcx.is_diagnostic_item(rustc_span::sym::Result, adt.did()) =>
        {
            arguments.type_at(0).is_unit()
                && std_type_of(tcx, arguments.type_at(1)) == Some(StdType::FmtError)
        }
        _ => false,
    }
}
