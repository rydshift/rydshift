//! # Semantic Analyzer: For Loop Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::ForLoop` variants.

use crate::semantic::{
    GenericParam, ResolvedExpressionKind, ResolvedType, SemanticAnalyzer, SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a `for` loop expression, managing the break and label contexts.
    pub(super) fn analyze_expr_for(
        &mut self,
        expr: &syn::ExprForLoop,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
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
    fn resolve_iterator_item_type(&mut self, iter_type: &ResolvedType<'id>) -> ResolvedType<'id> {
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

        // Try registry lookup for IntoIterator::Item
        // Clone the necessary data to avoid borrow issues with &mut self
        let registry_result = self.resolve_iterator_item_from_registry(iter_type);
        if let Some(item_type) = registry_result {
            return item_type;
        }

        ResolvedType::Unknown
    }

    /// Helper to resolve iterator Item type from registry, with proper generic substitution.
    fn resolve_iterator_item_from_registry(
        &mut self,
        iter_type: &ResolvedType<'id>,
    ) -> Option<ResolvedType<'id>> {
        use crate::registry::TypeRef as RegistryTypeRef;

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

        // First, clone the data we need from the registry to avoid borrow issues
        let registry_data: Option<(RegistryTypeRef, std::collections::HashMap<String, usize>)> = {
            let registry = self.project.registry.as_ref()?;

            let mut result = None;
            for trait_path in trait_paths {
                if let Some(impl_info) = registry.get_trait_impl(&type_name, trait_path)
                    && let Some(item_ref) = impl_info.associated_types.get("Item")
                {
                    result = Some((item_ref.clone(), impl_info.generic_param_indices.clone()));
                    break;
                }
            }
            result
        };

        let (item_type_ref, generic_param_indices) = registry_data?;

        // Build generic bindings from the iterator type using the registry's param indices
        let bindings = self.build_generic_bindings_from_indices(iter_type, &generic_param_indices);

        // Convert the TypeRef to ResolvedType with proper generic substitution
        Some(self.substitute_generics_in_type_ref(&item_type_ref, &bindings))
    }

    /// Build generic bindings using the registry's generic_param_indices.
    /// This is more accurate than the heuristic-based approach in helpers.rs.
    fn build_generic_bindings_from_indices(
        &self,
        receiver_type: &ResolvedType<'id>,
        param_indices: &std::collections::HashMap<String, usize>,
    ) -> std::collections::HashMap<String, ResolvedType<'id>> {
        let mut bindings = std::collections::HashMap::new();

        if let ResolvedType::Generic(g) = receiver_type {
            for (param_name, &index) in param_indices {
                if let Some(GenericParam::Type(ty)) = g.params.get(index) {
                    bindings.insert(param_name.clone(), ty.clone());
                }
            }
        }

        // Fall back to heuristic bindings if registry didn't provide indices
        if bindings.is_empty() {
            return self.build_generic_bindings(receiver_type);
        }

        bindings
    }
}
