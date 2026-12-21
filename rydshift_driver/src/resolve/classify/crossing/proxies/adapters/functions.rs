//! How a function pointer crosses: as a value of a function trait, with the number the program
//! knows the pointer by and the address the island does. Each side makes a pointer of its own of
//! the other's the first time it is given one, and gives that one again for the same pointer, so a
//! pointer is equal to itself wherever it has been, and one given back is the one it was made of.

use std::hash::{DefaultHasher, Hash, Hasher};

use rustc_attr_ir::LangItem;
use rustc_middle::ty::{self, Ty, TyCtxt, Upcast};
use rustc_span::Symbol;
use rydshift_ir::island::classification::refusals::UnproxiedMethod;
use rydshift_ir::island::shim::trampolines::{count_marker, trampolines_marker};
use rydshift_ir::island::shim::values::{FUNCTION_POINTER, table};

use super::super::values::visible::Visible;
use super::super::values::{Family, family};
use super::super::{bound_lifetimes_named, clauses_written, path_named, printed};
use super::Helper;
use super::convert::bounds::sized;
use super::convert::{CORE, STD};
use crate::resolve::Resolver;

/// The key of the function pointer type `pointer`, which what takes and gives one is named by,
/// and which counts the functions the program makes of it: the same whatever its lifetimes are
/// named.
pub(in crate::resolve) fn pointer_key<'tcx>(tcx: TyCtxt<'tcx>, pointer: Ty<'tcx>) -> String {
    let mut hasher = DefaultHasher::new();
    printed(tcx.erase_and_anonymize_regions(pointer)).hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// What a function pointer crosses by.
pub(super) struct Pointers<'tcx> {
    /// What the functions that take and give one are named by.
    pub(super) key: String,
    pub(super) helper: Helper,
    /// The island value a pointer of the island's is given as.
    pub(super) family: Family<'tcx>,
    /// What a type parameter that stands for a pointer of the program's is bound by.
    pub(super) bound: String,
}

/// What `parameter` meets where it is called as `pointer` is.
fn callable<'tcx>(
    tcx: TyCtxt<'tcx>,
    pointer: Ty<'tcx>,
    parameter: Ty<'tcx>,
) -> Option<Vec<ty::Clause<'tcx>>> {
    let function = tcx.lang_items().fn_trait()?;
    let output = tcx.lang_items().get(LangItem::FnOnceOutput)?;
    let signature = pointer.fn_sig(tcx);
    let handed = |signature: ty::FnSig<'tcx>| Ty::new_tup(tcx, signature.inputs());
    let called = signature
        .map_bound(|signature| ty::TraitRef::new(tcx, function, [parameter, handed(signature)]));
    let answers = signature.map_bound(|signature| ty::ProjectionClause {
        projection_term: ty::AliasTerm::new(
            tcx,
            ty::AliasTermKind::ProjectionTy { def_id: output },
            [parameter, handed(signature)],
        ),
        term: signature.output().into(),
    });
    Some(vec![called.upcast(tcx), answers.upcast(tcx)])
}

/// What `pointer`, the type of a function pointer, crosses by, or why one does not.
pub(super) fn pointers<'tcx>(
    resolver: &Resolver<'tcx>,
    pointer: Ty<'tcx>,
) -> Result<Pointers<'tcx>, UnproxiedMethod> {
    let tcx = resolver.tcx;
    let written = printed(pointer);
    let unreadable = || UnproxiedMethod::Unreadable {
        what: written.clone(),
    };
    let parameter = Ty::new_param(tcx, u32::MAX, Symbol::intern("__RydshiftFunction"));
    let mut clauses = callable(tcx, pointer, parameter).ok_or_else(unreadable)?;
    let bound = clauses_written(tcx, &clauses)
        .map_err(|what| UnproxiedMethod::Unreadable { what })?
        .first()
        .map(|clause| clause.replacen("__RydshiftFunction: ", "", 1))
        .ok_or_else(unreadable)?;
    clauses.extend(sized(tcx, parameter));
    // Every function that takes or gives such a pointer does so by the one island value.
    let function_trait = tcx.lang_items().fn_trait().ok_or_else(unreadable)?;
    let mut family = family(tcx, function_trait, parameter, &clauses, &[])?;
    family.told_apart(&written);
    // What makes and takes pointers names the island value's type, so it is written where that is.
    resolver.home(&mut family)?;
    let visible = match family.home {
        Some(module) => Visible::from_module(tcx, module),
        None => Visible::of(tcx),
    };
    if let Some(hidden) = visible.unnameable(tcx, pointer) {
        return Err(UnproxiedMethod::Unnameable {
            ty: path_named(tcx, hidden),
        });
    }
    let key = pointer_key(tcx, pointer);
    let (lifetimes, signature) =
        bound_lifetimes_named(tcx, pointer.fn_sig(tcx)).ok_or_else(unreadable)?;
    let function = Function {
        pointer: &written,
        bound: &bound,
        lifetimes: &lifetimes,
        inputs: signature.inputs().iter().map(printed).collect(),
        output: printed(signature.output()),
        entry: family.root(),
    };
    let helper = Helper {
        program: visible.renamed(&function.program(&key)),
        island: visible.renamed(&function.island(&key)),
        home: family.home,
        ..Helper::default()
    };
    Ok(Pointers {
        key,
        helper,
        family,
        bound: format!("{bound} + 'static"),
    })
}

/// A function pointer's type, as the code that makes and takes pointers of it writes it.
struct Function<'written> {
    pointer: &'written str,
    /// The bound of a function trait that a value called as the pointer is meets.
    bound: &'written str,
    /// The lifetimes the signature binds.
    lifetimes: &'written [String],
    inputs: Vec<String>,
    output: String,
    /// The island value a pointer of the island's is given as.
    entry: &'written str,
}

impl Function<'_> {
    fn arguments(&self) -> String {
        (0..self.inputs.len())
            .map(|index| format!("argument{index}"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn parameters(&self) -> String {
        self.inputs
            .iter()
            .enumerate()
            .map(|(index, ty)| format!("argument{index}: {ty}"))
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The program's half: the pointers it lent, by the number each is known by, and those it was
    /// given, by the address each has in the island.
    fn program(&self, key: &str) -> String {
        let Function {
            pointer,
            bound,
            entry,
            ..
        } = self;
        let arguments = self.arguments();
        // A static's name is upper case, and so is the key in it.
        let upper = key.to_uppercase();
        let table = |name: &str, of: &str| {
            format!(
                "static {name}_{upper}: {STD}::sync::Mutex<{STD}::vec::Vec<{of}>> = {STD}::sync::Mutex::new({STD}::vec::Vec::new());\n"
            )
        };
        let locked = |name: &str| {
            format!("{name}_{upper}.lock().unwrap_or_else({STD}::sync::PoisonError::into_inner)")
        };
        let lent_table = table("LENT", pointer);
        let given_table = table("GIVEN", &format!("(u64, {pointer})"));
        let lent = locked("LENT");
        let given = locked("GIVEN");
        format!(
            "{lent_table}{given_table}\
             #[doc(hidden)] pub fn {FUNCTION_POINTER}_{key}<__RydshiftFunction: {bound} + 'static>(function: __RydshiftFunction) -> {pointer} {{ let _ = (function,); {CORE}::unreachable!() }}\n\
             #[doc(hidden)] pub fn lent_{key}(pointer: {pointer}) -> ({pointer}, u64, u64) {{ \
             for (address, known) in {given}.iter() {{ if {CORE}::ptr::fn_addr_eq(*known, pointer) {{ return (pointer, 0, *address); }} }} \
             let mut number = 0u64; let mut lent = {lent}; \
             for known in lent.iter() {{ number += 1; if {CORE}::ptr::fn_addr_eq(*known, pointer) {{ return (pointer, number, 0); }} }} \
             lent.push(pointer); (pointer, number + 1, 0) }}\n\
             #[doc(hidden)] pub fn given_{key}(given: (u64, u64, {entry})) -> {pointer} {{ let (address, number, entry) = given; \
             if number != 0 {{ let mut at = 0u64; for known in {lent}.iter() {{ at += 1; if at == number {{ return *known; }} }} }} \
             let mut pointers = {given}; \
             for (known, pointer) in pointers.iter() {{ if *known == address {{ return *pointer; }} }} \
             let pointer = {FUNCTION_POINTER}_{key}(move |{arguments}| entry({arguments})); pointers.push((address, pointer)); pointer }}\n"
        )
    }

    /// The island's half: the functions of the program's it was lent, each by a function of the
    /// island's that calls it.
    fn island(&self, key: &str) -> String {
        let Function {
            pointer,
            bound,
            entry,
            output,
            ..
        } = self;
        let arguments = self.arguments();
        let parameters = self.parameters();
        let generics: Vec<String> = self
            .lifetimes
            .iter()
            .cloned()
            .chain(["const __RYDSHIFT_PLACE: usize".to_owned()])
            .collect();
        let generics = generics.join(", ");
        let (count, trampolines) = (count_marker(key), trampolines_marker(key));
        let held = format!("{STD}::boxed::Box<dyn {bound} + 'static>");
        let upper = key.to_uppercase();
        let locked =
            format!("LENT_{upper}.0.lock().unwrap_or_else({STD}::sync::PoisonError::into_inner)");
        let table = table(entry);
        format!(
            "struct Lent{upper}({STD}::sync::Mutex<{STD}::vec::Vec<(u64, {held})>>);\n\
             unsafe impl {CORE}::marker::Send for Lent{upper} {{}} unsafe impl {CORE}::marker::Sync for Lent{upper} {{}}\n\
             static LENT_{upper}: Lent{upper} = Lent{upper}({STD}::sync::Mutex::new({STD}::vec::Vec::new()));\n\
             fn trampoline_{key}<{generics}>({parameters}) -> {output} {{ \
             let function: *const (dyn {bound} + 'static) = match {locked}.get(__RYDSHIFT_PLACE) {{ {CORE}::option::Option::Some((_, function)) => &**function, {CORE}::option::Option::None => {CORE}::unreachable!() }}; \
             (unsafe {{ &*function }})({arguments}) }}\n\
             fn trampolines_{key}() -> [{pointer}; {count}] {{ [{trampolines}] }}\n\
             #[doc(hidden)] pub fn pointer_{key}<__RydshiftFunction: {bound} + 'static>(lent: (__RydshiftFunction, u64, u64)) -> {pointer} {{ let (function, number, address) = lent; \
             if address != 0 {{ return unsafe {{ {CORE}::mem::transmute::<usize, {pointer}>(address as usize) }}; }} \
             let mut lent = {locked}; \
             let place = match lent.iter().position(|(known, _)| *known == number) {{ {CORE}::option::Option::Some(place) => place, {CORE}::option::Option::None => {{ lent.push((number, {STD}::boxed::Box::new(function))); lent.len() - 1 }} }}; \
             match trampolines_{key}().get(place) {{ {CORE}::option::Option::Some(pointer) => *pointer, {CORE}::option::Option::None => {CORE}::panic!(\"rydshift: the island was given more functions of one signature than the program makes; this is a bug in rydshift\") }} }}\n\
             #[doc(hidden)] pub fn pointed_{key}(pointer: {pointer}) -> (u64, u64, {entry}) {{ \
             let number = match trampolines_{key}().iter().position(|known| {CORE}::ptr::fn_addr_eq(*known, pointer)) {{ {CORE}::option::Option::Some(place) => {locked}.get(place).map_or(0, |(number, _)| *number), {CORE}::option::Option::None => 0 }}; \
             (pointer as usize as u64, number, {table}::given(pointer)) }}\n"
        )
    }
}
