//! How each value an adapter takes or gives is written: its type as the island function the
//! adapter calls has it, and the code either side makes of it.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{self, Clause, GenericArg, Ty, TyCtxt, TypeFoldable, TypingEnv, Upcast};
use rustc_span::Symbol;
use rustc_type_ir::elaborate::supertraits;
use rustc_type_ir::fold_regions;
use rydshift_ir::island::classification::refusals::{CannotCross, Unproxied, UnproxiedMethod};

use super::super::values::Family;
use super::super::{path_named, printed, proxied_traits};
use super::Helper;
use super::polls::Polling;
use super::shapes::Container;
use super::signature::Declared;
use crate::resolve::Resolver;
use bounds::{Replacing, traits_of};
use records::Reached;

pub(super) mod bounds;
mod given;
mod records;
mod taken;

/// The standard library as code written into the crate names it.
pub(super) const STD: &str = "crate::__rydshift_extern_std";
pub(super) const CORE: &str = "crate::__rydshift_extern_core";

/// Which side's code of a crossing value is written: the one that makes it cross, or the one
/// that takes it.
#[derive(Clone, Copy)]
pub(super) enum Side {
    Made,
    Taken,
}

/// Why an adapter was not written.
pub(super) enum Unwritten {
    /// The crate has to be analysed with what was found of it first.
    Later,
    Refused(CannotCross),
}

impl From<CannotCross> for Unwritten {
    fn from(reason: CannotCross) -> Self {
        Unwritten::Refused(reason)
    }
}

/// A value as the island function has it, and the code that makes it on the side that gives it
/// and takes it on the other.
pub(super) struct Crossed<'tcx> {
    pub(super) ty: Ty<'tcx>,
    pub(super) made: String,
    pub(super) taken: String,
}

/// A type parameter the island function has for a value of the program's.
pub(super) struct Added {
    pub(super) name: String,
    /// What it is bound by, as each side's half writes it: the program's may be unsized.
    pub(super) program: String,
    pub(super) island: String,
}

/// What an adapter is made of as its values are written.
pub(super) struct Converting<'resolver, 'tcx> {
    pub(super) resolver: &'resolver Resolver<'tcx>,
    pub(super) def: LocalDefId,
    pub(super) declared: Declared<'tcx>,
    pub(super) polling: Option<Polling<'tcx>>,
    pub(super) added: Vec<Added>,
    pub(super) helpers: Vec<(String, Helper)>,
    pub(super) families: Vec<Family<'tcx>>,
    /// The trait objects whose allocations cross, by their keys.
    pub(super) objects: Vec<(String, super::objects::SharedObject)>,
    /// Whether an island value an adapter gives has no type in the crate yet.
    pub(super) later: bool,
    given: usize,
}

impl<'resolver, 'tcx> Converting<'resolver, 'tcx> {
    pub(super) fn new(
        resolver: &'resolver Resolver<'tcx>,
        def: LocalDefId,
        declared: Declared<'tcx>,
    ) -> Self {
        Converting {
            resolver,
            def,
            polling: Polling::new(resolver.tcx, &declared),
            added: Vec::new(),
            helpers: Vec::new(),
            families: Vec::new(),
            objects: Vec::new(),
            later: false,
            given: 0,
            declared,
        }
    }

    pub(super) fn tcx(&self) -> TyCtxt<'tcx> {
        self.resolver.tcx
    }

    /// `value` with each future's output written as what polls it gives.
    pub(super) fn polled<T: TypeFoldable<TyCtxt<'tcx>>>(&mut self, value: T) -> T {
        match &mut self.polling {
            Some(polling) => value.fold_with(polling),
            None => value,
        }
    }

    /// `ty` as the function's own body names it, its lifetimes inferred.
    fn inside(&self, ty: Ty<'tcx>) -> String {
        let tcx = self.tcx();
        let inferred = fold_regions(tcx, ty, |_, _| {
            ty::Region::new_early_param(
                tcx,
                ty::EarlyParamRegion {
                    index: u32::MAX,
                    name: Symbol::intern("'_"),
                },
            )
        });
        printed(inferred).replace("__RydshiftSelf", "Self")
    }

    /// `value` as a value of `written`.
    fn typed(written: &str, value: &str) -> String {
        format!("{{ let value: {written} = {value}; value }}")
    }

    /// The type of `ty` with `parts` for its parts, which `container` says it holds.
    fn holding(&self, ty: Ty<'tcx>, container: Container, parts: &[Ty<'tcx>]) -> Ty<'tcx> {
        let tcx = self.tcx();
        match (ty.kind(), container) {
            (_, Container::Record(record)) => self.record_holding(ty, record, parts),
            (ty::Adt(adt, arguments), _) => {
                let mut parts = parts.iter();
                let arguments: Vec<GenericArg<'tcx>> = arguments
                    .iter()
                    .map(|argument| {
                        argument
                            .as_type()
                            .and_then(|_| parts.next())
                            .map_or(argument, |part| (*part).into())
                    })
                    .collect();
                Ty::new_adt(tcx, *adt, tcx.mk_args(&arguments))
            }
            (ty::Array(_, length), _) => match parts.first() {
                Some(element) => Ty::new_array_with_const_len(tcx, *element, *length),
                None => ty,
            },
            (_, Container::Tuple) => Ty::new_tup(tcx, parts),
            _ => ty,
        }
    }

    /// `value`, of what `container` holds, each part made by `convert` of the expression that
    /// is it, on `side`: a record is taken apart where it is made to cross, and made again where
    /// it is taken, where `reached` says.
    fn mapped(
        &self,
        (container, reached): (Container, &Reached),
        side: Side,
        value: &str,
        convert: &[String],
    ) -> String {
        let only = convert.first().map_or("value", String::as_str);
        let second = convert.get(1).map_or("value", String::as_str);
        match container {
            Container::Record(record) => match (side, reached) {
                (Side::Made, Reached::Inline) => self.record_split(record, value, convert),
                (Side::Taken, Reached::Inline) => self.record_joined(record, value, convert),
                (Side::Made, Reached::Helped { values, key }) => {
                    self.record_split_helped(record, (values, key), value, convert)
                }
                (Side::Taken, Reached::Helped { values, key }) => {
                    self.record_joined_helped(record, (values, key), value, convert)
                }
            },
            Container::Option => format!(
                "match {value} {{ {CORE}::option::Option::Some(value) => {CORE}::option::Option::Some({only}), {CORE}::option::Option::None => {CORE}::option::Option::None }}"
            ),
            Container::Result => format!(
                "match {value} {{ {CORE}::result::Result::Ok(value) => {CORE}::result::Result::Ok({only}), {CORE}::result::Result::Err(value) => {CORE}::result::Result::Err({second}) }}"
            ),
            Container::ControlFlow => format!(
                "match {value} {{ {CORE}::ops::ControlFlow::Break(value) => {CORE}::ops::ControlFlow::Break({only}), {CORE}::ops::ControlFlow::Continue(value) => {CORE}::ops::ControlFlow::Continue({second}) }}"
            ),
            Container::Boxed => {
                format!("{{ let value = *{value}; {STD}::boxed::Box::new({only}) }}")
            }
            Container::Vector => format!(
                "{CORE}::iter::Iterator::collect::<{STD}::vec::Vec<_>>({CORE}::iter::Iterator::map({CORE}::iter::IntoIterator::into_iter({value}), |value| {only}))"
            ),
            Container::Array => format!("{value}.map(|value| {only})"),
            Container::Tuple => {
                let names: Vec<String> = (0..convert.len())
                    .map(|index| format!("part{index}"))
                    .collect();
                let made: Vec<String> = names
                    .iter()
                    .zip(convert)
                    .map(|(name, part)| format!("{{ let value = {name}; {part} }}"))
                    .collect();
                format!(
                    "{{ let ({},) = {value}; ({},) }}",
                    names.join(", "),
                    made.join(", ")
                )
            }
        }
    }

    pub(super) fn refused(&self, ty: Ty<'tcx>, why: UnproxiedMethod) -> Unwritten {
        let method = self.def.to_def_id();
        Unwritten::Refused(CannotCross::Unproxied {
            parameter: printed(self.tcx().erase_and_anonymize_regions(ty)),
            why: Box::new(Unproxied::Method {
                trait_name: path_named(self.tcx(), self.tcx().parent(method)),
                name: self.tcx().item_name(method).to_string(),
                why: Box::new(why),
            }),
        })
    }

    /// Whether every trait of `clauses` is implemented by `ty`, in place of `parameter`.
    fn implements(&self, ty: Ty<'tcx>, parameter: Ty<'tcx>, clauses: &[Clause<'tcx>]) -> bool {
        let tcx = self.tcx();
        let env = TypingEnv::post_analysis(tcx, self.def);
        let bounds: Vec<ty::PolyTraitRef<'tcx>> = traits_of(clauses);
        let copied = bounds
            .iter()
            .flat_map(|bound| supertraits(tcx, *bound))
            .filter(|bound| tcx.is_lang_item(bound.def_id(), LangItem::Copy));
        proxied_traits(tcx, &bounds).is_ok_and(|traits| {
            traits.into_iter().chain(copied).all(|bound| {
                let of = bound.map_bound(|trait_ref| {
                    trait_ref.fold_with(&mut Replacing {
                        tcx,
                        from: parameter,
                        to: ty,
                    })
                });
                self.resolver
                    .holds(env, tcx.erase_and_anonymize_regions(of).upcast(tcx))
            })
        })
    }

    /// A type parameter of the island function's for a value the program gives, bound by `bound`.
    fn add(&mut self, bound: &str, unsized_there: bool) -> String {
        let name = format!("__RydshiftTaken{}", self.added.len());
        self.added.push(Added {
            name: name.clone(),
            program: if unsized_there {
                format!("?{CORE}::marker::Sized + {bound}")
            } else {
                bound.to_owned()
            },
            island: bound.to_owned(),
        });
        name
    }

    fn parameter(&self, name: &str) -> Ty<'tcx> {
        Ty::new_param(self.tcx(), u32::MAX, Symbol::intern(name))
    }
}
