//! # Semantic Analyzer: For Loop Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::ForLoop` variants.

use crate::registry::{GenericParam, ResolvedType, SemanticAnalyzer, SymbolInfo};
use crate::semantic::ResolvedExpressionKind;
use syn;

impl<'a> SemanticAnalyzer<'a> {
    /// Analyzes a `for` loop expression, managing the break and label contexts.
    pub(super) fn analyze_expr_for(
        &mut self,
        expr: &syn::ExprForLoop,
    ) -> (ResolvedExpressionKind, ResolvedType) {
        let label = expr.label.as_ref().map(|l| l.name.ident.to_string());

        // Push context: `for` loops cannot break with a value.
        self.enter_loop(None, label.clone());

        let iterator = self.analyze_expr(&expr.expr);
        let item_type = self.resolve_iterator_item_type(&iterator.resolved_type);

        self.enter_scope(crate::semantic::ScopeKind::Loop);
        let pattern = self.analyze_pattern_with_type(&expr.pat, &item_type);
        let block = self.analyze_block(&expr.body);
        self.leave_scope();

        // Pop context after analysis.
        self.leave_loop();

        let kind = ResolvedExpressionKind::For {
            pattern,
            iterator: Box::new(iterator),
            block,
            label,
        };

        // The type of a `for` loop is always `()`.
        (kind, ResolvedType::Unit)
    }

    /// Resolves the `Item` associated type for the `IntoIterator` trait.
    fn resolve_iterator_item_type(&mut self, iter_type: &ResolvedType) -> ResolvedType {
        // Handle well-known generic containers
        match iter_type {
            ResolvedType::Generic(g) => {
                match g.base.name.as_str() {
                    // Collections that yield T
                    "Vec" | "VecDeque" | "LinkedList" | "HashSet" | "BTreeSet" | "BinaryHeap" => {
                        if let Some(GenericParam::Type(t)) = g.params.first() {
                            return t.clone();
                        }
                    }
                    // Maps that yield (K, V) tuples
                    "HashMap" | "BTreeMap" => {
                        if g.params.len() >= 2
                            && let (Some(GenericParam::Type(k)), Some(GenericParam::Type(v))) =
                                (g.params.first(), g.params.get(1))
                        {
                            return ResolvedType::Tuple(vec![k.clone(), v.clone()]);
                        }
                    }
                    // Option yields T (via into_iter)
                    "Option" => {
                        if let Some(GenericParam::Type(t)) = g.params.first() {
                            return t.clone();
                        }
                    }
                    // Result yields T (via into_iter on Ok)
                    "Result" => {
                        if let Some(GenericParam::Type(t)) = g.params.first() {
                            return t.clone();
                        }
                    }
                    // Range types yield the numeric type
                    "Range" | "RangeInclusive" | "RangeFrom" => {
                        if let Some(GenericParam::Type(t)) = g.params.first() {
                            return t.clone();
                        }
                    }
                    _ => {}
                }
            }
            ResolvedType::Slice(element_type) | ResolvedType::Array { element_type, .. } => {
                return *element_type.clone();
            }
            _ => {}
        }

        // Check local symbol table for IntoIterator impl
        if let ResolvedType::Named(named_type) = iter_type
            && let Some(symbol_info) = self.module().symbol_table.get(named_type.id)
        {
            let implemented_traits = match symbol_info {
                SymbolInfo::Struct {
                    implemented_traits, ..
                } => Some(implemented_traits),
                SymbolInfo::Enum {
                    implemented_traits, ..
                } => Some(implemented_traits),
                _ => None,
            };
            if let Some(traits) = implemented_traits {
                for impl_info in traits.values() {
                    if impl_info.trait_name == "IntoIterator"
                        && let Some(item_type) = impl_info.associated_types.get("Item")
                    {
                        return item_type.clone();
                    }
                }
            }
        }

        // Try DB lookup for IntoIterator::Item (unified storage)
        if let Some(item_type) = self.resolve_iterator_item_from_db(iter_type) {
            return item_type;
        }

        ResolvedType::Unknown
    }

    /// Helper to resolve iterator Item type from DB, with proper generic substitution.
    fn resolve_iterator_item_from_db(&self, iter_type: &ResolvedType) -> Option<ResolvedType> {
        let type_name = match iter_type {
            ResolvedType::Named(n) => n.name.clone(),
            ResolvedType::Generic(g) => g.base.name.clone(),
            _ => return None,
        };

        // Try various paths for IntoIterator
        let trait_paths = [
            "std::iter::IntoIterator",
            "core::iter::IntoIterator",
            "IntoIterator",
        ];

        for trait_path in trait_paths {
            if let Some(impl_info) = self.get_trait_impl_from_db(&type_name, trait_path)
                && let Some(item_type) = impl_info.associated_types.get("Item")
            {
                // Substitute generics if needed using trait-aware bindings
                let bindings = self.build_generic_bindings_for_trait(iter_type, trait_path);
                return Some(Self::substitute_generics(item_type.clone(), &bindings));
            }
        }

        None
    }
}
