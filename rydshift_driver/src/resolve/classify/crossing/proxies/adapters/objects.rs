//! A trait object in an allocation both sides share, `Rc<dyn Trait>` or `Arc<dyn Trait>` and their
//! weak references, which crosses as itself, one allocation by its link (`wire/objects.rs` of the
//! island's codec). For each such trait object the crate is analysed with an island function
//! generic over the object, whose export's proxy is what the island holds the program's objects
//! as, a family whose island value is what the program holds the island's objects as, and a
//! function of the program's that makes an object of one of those, which the back ends make the
//! codec of.

use std::hash::{DefaultHasher, Hash, Hasher};

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_type_ir::fold_regions;
use rydshift_ir::island::classification::refusals::UnproxiedMethod;
use rydshift_ir::island::shim::proxies_path;
use rydshift_ir::island::shim::values::{ADAPTED_PREFIX, table_path, wire_path};

use super::super::printed;
use super::super::unparenthesised::unparenthesised;
use super::super::values::homes::{deeper, exports_of, values_of};
use super::super::values::is_values_module;
use super::super::values::named::written_visibility;
use super::Helper;
use super::convert::bounds::{bounded, object_clauses};
use super::convert::{CORE, Converting, Crossed, STD, Unwritten};
use crate::resolve::Resolver;

/// What the program's function that names a trait object's export and island value is called,
/// before the object's key.
pub(in crate::resolve) const SHARES_PREFIX: &str = "__rydshift_shares_object_";

/// What the program's function that calls a trait object's island function at the object is
/// called, before the object's key.
pub(in crate::resolve) const HOLDS_PREFIX: &str = "__rydshift_holds_object_";

/// A trait object the crate shares allocations of with its island, as the island writes it, and
/// the island value of the island's objects of it.
#[derive(Clone)]
pub(in crate::resolve) struct SharedObject {
    pub(in crate::resolve) object: String,
    pub(in crate::resolve) family: String,
    /// The module of island values its island value is written in.
    pub(in crate::resolve) values: String,
    /// The module what names the object is written in, where it is not the root
    /// (`values/homes.rs`).
    pub(in crate::resolve) home: Option<LocalDefId>,
}

/// What every analysis of the crate names `object`, a trait object, by.
pub(in crate::resolve) fn object_key<'tcx>(tcx: TyCtxt<'tcx>, object: Ty<'tcx>) -> String {
    let mut hasher = DefaultHasher::new();
    printed(tcx.erase_and_anonymize_regions(object)).hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

/// The island function whose export's proxy the island holds the program's objects of the trait
/// object `key` names as.
fn registration(key: &str) -> String {
    format!("{ADAPTED_PREFIX}object_{key}")
}

/// The key of the trait object `name` is the island function of, where it is one.
pub(in crate::resolve) fn registered_key(name: &str) -> Option<&str> {
    name.strip_prefix(ADAPTED_PREFIX)?.strip_prefix("object_")
}

/// The function of the module of island values called `name`, where the crate has it.
fn values_function(tcx: TyCtxt<'_>, name: &str) -> Option<LocalDefId> {
    tcx.hir_crate_items(()).definitions().find(|def| {
        tcx.def_kind(*def) == DefKind::Fn
            && tcx
                .opt_local_parent(*def)
                .is_some_and(|parent| is_values_module(tcx, parent))
            && tcx.item_name(def.to_def_id()).as_str() == name
    })
}

/// Whether the crate is analysed with what an allocation of `object`, a trait object, crosses by.
pub(in crate::resolve) fn shares_object<'tcx>(tcx: TyCtxt<'tcx>, object: Ty<'tcx>) -> bool {
    values_function(tcx, &format!("{SHARES_PREFIX}{}", object_key(tcx, object))).is_some()
}

impl<'tcx> Converting<'_, 'tcx> {
    /// `value`, of `ty`, a shared allocation of `object`, which crosses as itself once the crate
    /// is analysed with what it crosses by.
    pub(super) fn shared_object(
        &mut self,
        ty: Ty<'tcx>,
        object: Ty<'tcx>,
        value: &str,
    ) -> Result<Crossed<'tcx>, Unwritten> {
        let tcx = self.tcx();
        // An object that borrows for a lifetime of its own is the `'static` one's, coerced: what
        // the island holds of it, and the program's stand-in of the island's, borrow nothing.
        let object = fold_regions(tcx, object, |_, _| tcx.lifetimes.re_static);
        let written = printed(self.polled(object));
        let bound = bounded(&written).ok_or_else(|| {
            self.refused(
                ty,
                UnproxiedMethod::Unreadable {
                    what: written.clone(),
                },
            )
        })?;
        let parameter = self.next_given();
        let clauses = object_clauses(tcx, object, parameter);
        let others = std::mem::take(&mut self.later);
        // An object both sides share is registered once, with none of a call's types at hand.
        if let Some(named) = object
            .walk()
            .filter_map(|part| part.as_type())
            .find(|part| matches!(part.kind(), rustc_middle::ty::Param(_)))
        {
            return Err(self.refused(
                ty,
                UnproxiedMethod::Mentions {
                    parameter: written.clone(),
                    bound: printed(named),
                },
            ));
        }
        let crossed = self.island_value(ty, parameter, clauses, Vec::new())?;
        // Until the crate has the family's struct, what makes an object of one is not written: an
        // analysis after names it.
        let unwritten = self.later;
        self.later |= others;
        let key = object_key(tcx, object);
        let registered = registration(&key);
        let family = crossed.family().to_owned();
        // What names the object is written where it can, which sees the island value's too.
        let family_home = self.families.last().and_then(|found| found.home);
        let home = deeper(tcx, family_home, self.resolver.home_of(object, []));
        // Each is as visible as the trait, which its signature names.
        let visibility = written_visibility(tcx, [object, crossed.ty].into_iter());
        let declared = format!(
            "{visibility} fn {registered}<__RydshiftObject: ?{CORE}::marker::Sized + {bound}>() {{}}\n"
        );
        // The object an island value of the island's is to the program, by its signature, and the
        // call of the export at the object, whose proxies the back ends make the program's
        // objects' entries of, and which never runs. The object is written as a generic
        // argument, which needs no parentheses around it.
        let shares = unparenthesised(&format!(
            "{visibility} fn {SHARES_PREFIX}{key}(stand_in: {STD}::boxed::Box<{stand_in}>) -> {STD}::boxed::Box<{written}> {{ stand_in }}\n{visibility} fn {HOLDS_PREFIX}{key}() {{ {registered}::<{written}>() }}\n",
            stand_in = printed(crossed.ty),
        ));
        let program = if unwritten {
            declared.clone()
        } else {
            format!("{declared}{shares}")
        };
        self.helpers.push((
            format!("object_{key}"),
            Helper {
                program,
                island: declared,
                home,
                ..Helper::default()
            },
        ));
        self.objects.push((
            key,
            SharedObject {
                object: written,
                family,
                values: values_of(tcx, family_home),
                home,
            },
        ));
        Ok(Crossed {
            ty: self.polled(ty),
            made: value.to_owned(),
            taken: value.to_owned(),
        })
    }
}

/// Each program's function that makes an object of a trait object an earlier analysis shared,
/// and the object.
pub(super) fn shares_functions(tcx: TyCtxt<'_>) -> Vec<(LocalDefId, Ty<'_>)> {
    tcx.hir_crate_items(())
        .definitions()
        .filter(|def| tcx.def_kind(*def) == DefKind::Fn)
        .filter(|def| {
            tcx.opt_local_parent(*def)
                .is_some_and(|module| is_values_module(tcx, module))
                && tcx
                    .item_name(def.to_def_id())
                    .as_str()
                    .starts_with(SHARES_PREFIX)
        })
        .filter_map(|def| {
            let signature = tcx
                .fn_sig(def)
                .instantiate_identity()
                .skip_normalization()
                .skip_binder();
            Some((def, signature.output().boxed_ty()?))
        })
        .collect()
}

/// The island's impl of `Held` for the trait object `shared` describes, which an allocation of it
/// crosses by, or nothing where the crate is not yet analysed with its island function.
pub(in crate::resolve) fn held_impl(
    resolver: &Resolver<'_>,
    key: &str,
    shared: &SharedObject,
) -> Option<String> {
    let def = values_function(resolver.tcx, &registration(key))?;
    let symbol = resolver.symbol_of(def.to_def_id())?;
    let proxy = format!(
        "{}::__RydshiftProxy0",
        proxies_path(
            &exports_of(resolver.tcx, shared.home),
            &format!("island_{}", symbol.index)
        )
    );
    let object = &shared.object;
    // One impl holds the object for every lifetime it may borrow for.
    let bound = bounded(object)?;
    let bound = bound.strip_suffix(" + 'static").unwrap_or(&bound);
    let held = format!("(dyn {bound} + '__rydshift_object)");
    let table = format!(
        "{}::of::<{object}>()",
        table_path(&shared.values, &shared.family)
    );
    let wire = wire_path();
    let pointed = |module: &str, pointer: &str, kind: &str| {
        format!(
            "fn {kind}(read: {proxy}) -> {STD}::{module}::{pointer}<Self> {{ {wire}::objects::{module}::made(read) }} \
             fn reserve_{kind}(_input: &{wire}::Input<'_>) -> {CORE}::option::Option<*const Self> {{ {CORE}::option::Option::None }} \
             unsafe fn fill_{kind}(_at: *const Self, read: {proxy}) -> {STD}::{module}::{pointer}<Self> {{ {wire}::objects::{module}::made(read) }} \
             fn let_go_{kind}(held: {STD}::{module}::{pointer}<Self>, parted: {wire}::held::Parted<'_>) -> {CORE}::result::Result<bool, {wire}::TooLong> {{ {wire}::objects::{module}::let_go::<{proxy}, Self>(held, parted) }} \
             fn dead_{kind}(_extent: usize) -> {STD}::{module}::Weak<Self> {{ {wire}::objects::{module}::dead::<{proxy}>() }} "
        )
    };
    // A method of the object that takes `self: Rc<Self>` is handed the object's allocation.
    let shared = |module: &str, pointer: &str| {
        format!(
            "impl {wire}::objects::Shared for {STD}::{module}::{pointer}<{proxy}> {{ type Object = {STD}::{module}::{pointer}<{object}>; fn shared(self) -> {STD}::{module}::{pointer}<{object}> {{ self }} }}\n"
        )
    };
    Some(format!(
        "{}{}impl<'__rydshift_object> {wire}::held::Held for {held} {{ type Read = {proxy}; \
         fn read(input: &mut {wire}::Input<'_>) -> {CORE}::result::Result<{proxy}, {wire}::Malformed> {{ {wire}::objects::read(input) }} \
         fn write(&self, output: &mut {STD}::vec::Vec<u8>) -> {CORE}::result::Result<(), {wire}::TooLong> {{ {wire}::objects::write::<{proxy}, _, Self>(self, {table}, output) }} \
         fn place(&self, _numbers: {STD}::vec::Vec<u64>) {{}} \
         {}{}}}\n",
        shared("rc", "Rc"),
        shared("sync", "Arc"),
        pointed("sync", "Arc", "arc"),
        pointed("rc", "Rc", "rc"),
    ))
}
