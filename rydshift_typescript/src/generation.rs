//! Each item of a module generated, and the expressions, types, patterns and statements of its bodies compiled.

use std::cell::RefCell;
use std::collections::HashSet;

use super::TsCodegen;
use oxc_ast::ast::{Expression as JsExpression, Statement, TSType};
use rydshift_ir::adt::Adt;
use rydshift_ir::body::{Block, Statement as IrStatement};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::{Constant, Function, Impl, Item, Trait, TypeAlias};
use rydshift_ir::pattern::Pattern;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

/// The records of impls a record written before them holds, declared unfilled before every
/// record and filled where they are written.
#[derive(Default)]
pub(crate) struct Unfilled<'a> {
    pub(crate) reached_early: RefCell<HashSet<SymbolId>>,
    pub(crate) declarations: RefCell<Vec<Statement<'a>>>,
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// Every item of the module that is transpiled, in order.
    pub(super) fn generate_items(&self) -> Vec<Vec<Statement<'a>>> {
        let mut generated: Vec<_> = self
            .module
            .items
            .iter()
            .filter(|item| self.items.includes(item.symbol()))
            .map(|item| self.generate_item(item))
            .collect();
        let (ordered, reached_early) = ordered_implementations(self.module);
        *self.unfilled.reached_early.borrow_mut() = reached_early;
        let records: Vec<_> = ordered
            .into_iter()
            .filter(|implementation| self.items.includes(implementation.symbol))
            .map(|implementation| self.generate_impl_record(implementation))
            .collect();
        generated.push(self.unfilled.declarations.take());
        generated.extend(records);
        generated
    }

    /// One item, by its kind.
    pub(super) fn generate_item(&self, item: &'ir Item) -> Vec<Statement<'a>> {
        self.reject_untranslated_declarations(item);
        match item {
            Item::Adt(adt) => self.generate_adt(adt),
            Item::TypeAlias(alias) => self.generate_type_alias(alias),
            Item::Constant(constant) => self.generate_constant(constant),
            Item::Function(function) => self.generate_function(function),
            Item::Trait(trait_item) => self.generate_trait(trait_item),
            Item::Impl(implementation) => self.generate_impl(implementation),
        }
    }

    pub(super) fn generate_adt(&self, adt: &'ir Adt) -> Vec<Statement<'a>> {
        self.adt_declarations(adt)
    }

    pub(super) fn generate_type_alias(&self, alias: &'ir TypeAlias) -> Vec<Statement<'a>> {
        self.type_alias_declaration(alias).into_iter().collect()
    }

    pub(super) fn generate_constant(&self, constant: &'ir Constant) -> Vec<Statement<'a>> {
        self.constant_declaration(constant)
    }

    pub(super) fn generate_function(&self, function: &'ir Function) -> Vec<Statement<'a>> {
        self.function_declarations(function)
    }

    pub(super) fn generate_trait(&self, trait_item: &'ir Trait) -> Vec<Statement<'a>> {
        self.vtable_alias(trait_item)
            .into_iter()
            .chain(self.record_aliases(trait_item))
            .chain(
                trait_item
                    .methods
                    .iter()
                    .filter_map(|method| method.default.as_ref())
                    .flat_map(|function| {
                        self.generate_impl_function(function, &trait_item.generics, true)
                    }),
            )
            .collect()
    }

    pub(super) fn generate_impl(&self, implementation: &'ir Impl) -> Vec<Statement<'a>> {
        let mut statements = Vec::new();
        if !implementation.on_its_type() {
            // A dependency's impl of a platform type is generated as far as it is reached.
            for function in implementation.functions.iter().filter(|function| {
                implementation.trait_ref.is_some() || self.items.includes(function.symbol)
            }) {
                let located_callables = !implementation.trait_ref.as_ref().is_some_and(|bound| {
                    bound.trait_id
                        == rydshift_ir::call::TraitId::Std(
                            rydshift_ir::std_item::StdTrait::Iterator,
                        )
                        && self
                            .krate
                            .symbols
                            .get(function.symbol)
                            .is_some_and(|symbol| {
                                matches!(symbol.name.as_str(), "fold" | "try_fold")
                            })
                });
                statements.extend(self.generate_impl_function(
                    function,
                    &implementation.generics,
                    located_callables,
                ));
            }
        }
        // A trait impl is reached whole, as its record names every member, and a generic one's
        // record computes its constants itself; an inherent impl's are reached each on its own.
        let generic = !implementation.generics.params.is_empty();
        for constant in implementation
            .associated_constants
            .iter()
            .filter(|constant| match &implementation.trait_ref {
                Some(_) => !generic,
                None => self.items.includes(constant.symbol),
            })
        {
            statements.extend(self.constant_declaration(constant));
        }
        statements
    }

    /// `expression`'s value: an addressed reference stored as its `Ref` is read as the value it
    /// refers to (`expressions/addressed.rs`).
    pub(crate) fn compile_expr(&self, expression: &Expression) -> JsExpression<'a> {
        if let Some(standing) = self.standing_for(expression) {
            return standing;
        }
        let value = self.expression(expression);
        self.read_addressed(expression, value)
    }

    pub(crate) fn compile_type(&self, ty: &Type) -> TSType<'a> {
        self.ts_type(ty)
    }

    pub(crate) fn compile_pattern(
        &self,
        pattern: &Pattern,
        value: JsExpression<'a>,
    ) -> JsExpression<'a> {
        self.pattern_condition(pattern, value)
    }

    pub(crate) fn compile_block(&self, block: &Block) -> Vec<Statement<'a>> {
        self.collect(|| self.block_into(block, &super::body::Dest::Discard, &Type::Unit))
    }

    pub(crate) fn compile_statement(&self, statement: &IrStatement) -> Vec<Statement<'a>> {
        self.collect(|| self.emit_ir_statement(statement))
    }
}

/// Implementations in dependency order, so a record exists before another record embeds it, and
/// those a record before them embeds, as records whose impls reach one another do.
fn ordered_implementations(module: &rydshift_ir::Module) -> (Vec<&Impl>, HashSet<SymbolId>) {
    let implementations: Vec<_> = module
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Impl(implementation) => Some(implementation),
            Item::Adt(_)
            | Item::TypeAlias(_)
            | Item::Constant(_)
            | Item::Function(_)
            | Item::Trait(_) => None,
        })
        .collect();
    let by_symbol: rustc_hash::FxHashMap<SymbolId, &Impl> = implementations
        .iter()
        .map(|implementation| (implementation.symbol, *implementation))
        .collect();
    let mut walk = Walk::default();
    for implementation in &implementations {
        visit_implementation(implementation, &by_symbol, &mut walk);
    }
    (walk.ordered, walk.early)
}

/// The walk of impls in dependency order.
#[derive(Default)]
struct Walk<'ir> {
    visiting: HashSet<SymbolId>,
    complete: HashSet<SymbolId>,
    ordered: Vec<&'ir Impl>,
    /// Each impl a dependency of an impl being visited reaches again, written after it.
    early: HashSet<SymbolId>,
}

fn visit_implementation<'ir>(
    implementation: &'ir Impl,
    by_symbol: &rustc_hash::FxHashMap<SymbolId, &'ir Impl>,
    walk: &mut Walk<'ir>,
) {
    if walk.complete.contains(&implementation.symbol) {
        return;
    }
    if !walk.visiting.insert(implementation.symbol) {
        walk.early.insert(implementation.symbol);
        return;
    }
    let mut dependencies = Vec::new();
    for proof in implementation
        .copy_parts
        .iter()
        .chain(implementation.trait_bounds.iter().flatten())
        .chain(
            implementation
                .associated_types
                .iter()
                .flat_map(|associated| &associated.proofs),
        )
    {
        proof_dependencies(proof, &mut dependencies);
    }
    for dependency in dependencies {
        if let Some(required) = by_symbol.get(&dependency) {
            visit_implementation(required, by_symbol, walk);
        }
    }
    walk.visiting.remove(&implementation.symbol);
    if walk.complete.insert(implementation.symbol) {
        walk.ordered.push(implementation);
    }
}

fn proof_dependencies(proof: &Proof, dependencies: &mut Vec<SymbolId>) {
    proof_impls(proof, dependencies, &mut rustc_hash::FxHashSet::default());
}

/// The impls `proof` selects past the proofs `met` holds the places of: a proof met again inside
/// the proofs of other bounds is the same proof, whose impls are already there.
fn proof_impls(
    proof: &Proof,
    dependencies: &mut Vec<SymbolId>,
    met: &mut rustc_hash::FxHashSet<usize>,
) {
    if !met.insert(proof.place()) {
        return;
    }
    if let ProofSource::Local(symbol) = &proof.source {
        dependencies.push(*symbol);
    }
    for nested in proof.nested.iter().chain(&proof.supertraits) {
        proof_impls(nested, dependencies, met);
    }
    if let ProofSource::AssociatedTypeBound { source, .. } = &proof.source {
        proof_impls(source, dependencies, met);
    }
}
