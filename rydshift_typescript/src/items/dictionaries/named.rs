//! The vtable of a trait an object of which names an object of the trait again, as one whose
//! method returns `Box<dyn Trait>` does. TypeScript writes a type that holds itself only through
//! a name, so such a trait declares its objects' vtable as an alias of its own name, generic over
//! the trait's type parameters and the associated types an object fixes, its supertraits' among
//! them, and its objects name it.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use oxc_ast::ast::{Statement, TSType};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericArgument, GenericParamKind, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{AssociatedTypeId, ObjectBinding, TraitObject, Type};

use super::super::super::TsCodegen;
use super::super::super::js::TypeParam;

/// The name of the vtable alias's parameter for the associated type at `index` among those an
/// object fixes: no Rust parameter's name holds a `$`.
fn associated_parameter(index: usize) -> String {
    format!("$Associated{index}")
}

/// The user traits whose objects `ty` names.
fn objects_named(ty: &Type, named: &RefCell<BTreeSet<SymbolId>>) {
    ty.replaced(&|part| {
        if let Type::TraitObject(object) = part
            && let TraitId::User(symbol) = object.trait_id
        {
            named.borrow_mut().insert(symbol);
        }
        None
    });
}

impl<'a> TsCodegen<'_, 'a> {
    /// The associated types an object of `trait_item` fixes, each with the trait that declares
    /// it: the trait's own and those of its supertraits, inherited ones among them.
    fn fixed_by_objects(&self, trait_item: &Trait) -> Vec<(TraitRef, AssociatedTypeId)> {
        let Some(span) = self.symbol_span(trait_item.symbol) else {
            return Vec::new();
        };
        let mut fixed: Vec<(TraitRef, AssociatedTypeId)> = Vec::new();
        for (held, _) in self.vtable_members(trait_item, span).unwrap_or_default() {
            let declared: Vec<AssociatedTypeId> = match self.index.user_trait(held.trait_id) {
                Some(declaration) => declaration
                    .associated_types
                    .iter()
                    .filter(|declared| !declared.requires_sized_self)
                    .map(|declared| declared.id.clone())
                    .collect(),
                None => self
                    .dictionary_projections(&held)
                    .into_iter()
                    .filter_map(|projection| {
                        let Type::Projection { associated, .. } = projection else {
                            return None;
                        };
                        Some(associated)
                    })
                    .collect(),
            };
            // Two supertraits may each declare one of a name, as `Index` and `Future` an `Output`.
            for id in declared {
                if !fixed
                    .iter()
                    .any(|(declaring, known)| *known == id && declaring.trait_id == held.trait_id)
                {
                    fixed.push((held.clone(), id));
                }
            }
        }
        fixed
    }

    /// Whether an object of the trait `symbol` names its vtable by the trait's alias: whether
    /// writing the vtable out would reach an object of the trait again.
    pub(crate) fn names_its_vtable(&self, symbol: SymbolId) -> bool {
        self.named_vtables
            .get_or_init(|| self.self_naming_traits())
            .contains(&symbol)
    }

    /// The traits whose objects' vtables, written out, reach an object of the same trait: each
    /// trait names the objects its methods' signatures and its supertraits name, and those of
    /// its supertraits of the crate's, whose records its vtable holds.
    fn self_naming_traits(&self) -> BTreeSet<SymbolId> {
        let names: BTreeMap<SymbolId, BTreeSet<SymbolId>> = self
            .index
            .traits()
            .map(|trait_item| {
                let named = RefCell::new(BTreeSet::new());
                for method in &trait_item.methods {
                    for ty in method.params.iter().chain(std::iter::once(&method.output)) {
                        objects_named(ty, &named);
                    }
                }
                for supertrait in &trait_item.supertraits {
                    if let TraitId::User(symbol) = supertrait.trait_id {
                        named.borrow_mut().insert(symbol);
                    }
                    for ty in supertrait.types() {
                        objects_named(ty, &named);
                    }
                }
                (trait_item.symbol, named.into_inner())
            })
            .collect();
        names
            .keys()
            .copied()
            .filter(|start| {
                let mut seen = BTreeSet::new();
                let mut pending: Vec<SymbolId> =
                    names.get(start).into_iter().flatten().copied().collect();
                while let Some(next) = pending.pop() {
                    if next == *start {
                        return true;
                    }
                    if seen.insert(next) {
                        pending.extend(names.get(&next).into_iter().flatten().copied());
                    }
                }
                false
            })
            .collect()
    }

    /// `export type Trait<...> = vtable`, for a trait whose objects name their vtable: the
    /// vtable at the trait's own parameters and at a parameter for each associated type an
    /// object fixes.
    pub(crate) fn vtable_alias(&self, trait_item: &Trait) -> Option<Statement<'a>> {
        if !self.names_its_vtable(trait_item.symbol) {
            return None;
        }
        let name = self.naming.symbols.get(&trait_item.symbol)?;
        let own: Vec<_> = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self)
            .collect();
        let arguments: Vec<GenericArgument> = own
            .iter()
            .map(|param| match &param.kind {
                GenericParamKind::Type => GenericArgument::Type(Type::Parameter(param.id.clone())),
                GenericParamKind::Const(_) => GenericArgument::Const(
                    rydshift_ir::call::ConstArgument::Parameter(param.id.clone()),
                ),
            })
            .collect();
        // Each associated type an object fixes is a projection no impl gives, which the alias
        // declares a parameter for.
        let associated: Vec<_> = self
            .fixed_by_objects(trait_item)
            .into_iter()
            .enumerate()
            .map(|(index, (declaring, id))| {
                let placeholder = Type::Projection {
                    trait_ref: Box::new(TraitRef {
                        self_ty: Type::Unit,
                        ..declaring.clone()
                    }),
                    associated: id.clone(),
                };
                (declaring, id, placeholder, associated_parameter(index))
            })
            .collect();
        let before = self.applied_names.borrow().clone();
        self.applied_names.borrow_mut().extend(
            associated
                .iter()
                .map(|(_, _, placeholder, parameter)| (placeholder.clone(), parameter.clone())),
        );
        let fixed: Vec<ObjectBinding> = associated
            .iter()
            .map(|(declaring, id, placeholder, _)| ObjectBinding {
                trait_id: declaring.trait_id,
                arguments: declaring.arguments.clone(),
                associated: id.clone(),
                ty: placeholder.clone(),
            })
            .collect();
        let vtable =
            self.as_program(|| self.user_dyn_vtable_type(trait_item.symbol, &arguments, &fixed));
        *self.applied_names.borrow_mut() = before;
        let type_params: Vec<String> = own
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| self.generic_parameter(&param.id))
            .chain(
                associated
                    .iter()
                    .map(|(_, _, _, parameter)| parameter.clone()),
            )
            .collect();
        Some(self.js.type_alias(
            &name.binding,
            self.naming.exports.contains(&trait_item.symbol),
            TypeParam::unconstrained(&type_params),
            vtable,
        ))
    }

    /// The vtable of `object`, of a trait that names it: the trait's alias at the object's type
    /// arguments and the associated types it fixes.
    pub(super) fn named_vtable_type(&self, symbol: SymbolId, object: &TraitObject) -> TSType<'a> {
        let Some(trait_item) = self.index.user_trait(TraitId::User(symbol)) else {
            return self.js.ty_never();
        };
        let Some(span) = self.symbol_span(symbol) else {
            return self.js.ty_never();
        };
        let types = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self)
            .zip(&object.arguments)
            .filter_map(|(param, argument)| match (&param.kind, argument) {
                (GenericParamKind::Type, GenericArgument::Type(ty)) => Some(self.compile_type(ty)),
                (GenericParamKind::Type, GenericArgument::Const(_))
                | (GenericParamKind::Const(_), _) => None,
            });
        let associated =
            self.fixed_by_objects(trait_item)
                .into_iter()
                .map(|(declaring, declared)| {
                    object
                        .fixed(&declaring, &declared)
                        .map_or_else(|| self.js.ty_unknown(), |value| self.compile_type(value))
                });
        self.js.ty_ref(
            &self.type_name(symbol, span),
            types.chain(associated).collect(),
        )
    }
}
