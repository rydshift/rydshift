//! The constructors in the island of the types whose values stay there: each builds a value of
//! one variant of fields written in one order, for code that cannot run in the island.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_hir::def_id::DefId;
use rustc_middle::ty::GenericArgs;
use rydshift_ir::generics::Generics;
use rydshift_ir::island::home::{Island, IslandExport, IslandParam, Reached};
use rydshift_ir::island::select::Through;
use rydshift_ir::item::{CallerKind, Code, Function, FunctionKind, Lending};
use rydshift_ir::symbol::{Symbol, SymbolId};

use super::Resolver;

/// A variant of a struct or an enum of the crate, and the order its fields are written in.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Constructed {
    pub adt: DefId,
    pub variant: VariantIdx,
    pub order: Vec<FieldIdx>,
}

/// Each constructor named so far, with its symbol.
#[derive(Default)]
pub struct Constructors {
    named: Vec<(Constructed, SymbolId)>,
}

impl Resolver<'_> {
    /// The symbol of the constructor of `constructed`, named in the module of its type.
    pub fn constructor(&self, constructed: &Constructed) -> Option<SymbolId> {
        if let Some((_, symbol)) = self
            .constructors
            .borrow()
            .named
            .iter()
            .find(|(known, _)| known == constructed)
        {
            return Some(*symbol);
        }
        let tcx = self.tcx;
        let local = constructed.adt.as_local()?;
        let module = self.module_of(tcx.parent_module_from_def_id(local).to_local_def_id())?;
        let declared = tcx.adt_def(constructed.adt).variant(constructed.variant);
        // A type with several orders of a variant's fields has a constructor of each.
        let earlier = self
            .constructors
            .borrow()
            .named
            .iter()
            .filter(|(known, _)| {
                known.adt == constructed.adt && known.variant == constructed.variant
            })
            .count();
        let mut name = format!("{}_{}", tcx.item_name(constructed.adt), declared.name);
        if earlier > 0 {
            name.push_str(&format!("_{earlier}"));
        }
        let symbol = self.symbols.borrow_mut().add(Symbol {
            name,
            module,
            span: self.span(tcx.def_span(constructed.adt)),
        });
        self.constructors
            .borrow_mut()
            .named
            .push((constructed.clone(), symbol));
        Some(symbol)
    }

    /// The constructor of `constructed` when an island exports it: what translated code builds
    /// such a value with.
    pub fn exported_constructor(&self, constructed: &Constructed) -> Option<SymbolId> {
        self.constructors
            .borrow()
            .named
            .iter()
            .find(|(known, _)| known == constructed)
            .map(|(_, symbol)| *symbol)
            .filter(|symbol| self.islands.contains_key(symbol))
    }

    /// The exported constructors of `adt`, as functions the IR reaches through the island.
    pub fn constructor_functions(&self, adt: DefId) -> Vec<Function> {
        let tcx = self.tcx;
        let span = tcx.def_span(adt);
        let named = self.constructors.borrow().named.clone();
        let arguments = GenericArgs::identity_for_item(tcx, adt);
        named
            .into_iter()
            .filter(|(constructed, _)| constructed.adt == adt)
            .filter_map(|(constructed, symbol)| {
                let entry = match &self.islands.get(&symbol)?.through {
                    Through::Whole { entry, .. } => entry,
                    // A constructor is generic over nothing its type keeps values by.
                    Through::Instances(_) => return None,
                };
                let declared = tcx.adt_def(adt).variant(constructed.variant);
                let params = constructed
                    .order
                    .iter()
                    .zip(&entry.params)
                    .map(|(field, name)| {
                        let ty = declared.fields.get(*field)?.ty(tcx, arguments);
                        self.gather_proofs_of(adt, ty.skip_normalization(), span);
                        Some(IslandParam {
                            name: name.clone(),
                            ty: self.resolve_type(ty.skip_normalization(), span),
                        })
                    })
                    .collect::<Option<Vec<IslandParam>>>()?;
                let output = tcx.type_of(adt).instantiate_identity().skip_normalization();
                Some(Function {
                    symbol,
                    kind: FunctionKind::Function,
                    caller: CallerKind::Own,
                    requirement: None,
                    lending: vec![Lending::Kept; params.len()],
                    generics: Generics::default(),
                    output: self.resolve_type(output, span),
                    code: Code::Island(Island {
                        params,
                        reached: Reached::Whole(IslandExport {
                            name: entry.name.clone(),
                            convention: entry.convention,
                            order: entry.order.clone(),
                            goes_home: entry.goes_home.clone(),
                            lent_text: entry.lent_text,
                            lent_values: entry.lent_values,
                            lent_layouts: entry.lent_layouts.clone(),
                        }),
                    }),
                    reachable: false,
                    declared: None,
                })
            })
            .collect()
    }
}
