//! # Semantic Analyzer: For Loop Expression Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::ForLoop` variants.

use crate::semantic::{
    ResolvedExpressionKind, ResolvedType, SemanticAnalyzer,
    SymbolInfo,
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
        self.loop_break_type_stack.push(None);
        self.loop_label_stack.push(label.clone());

        let iterator = self.analyze_expr(&expr.expr);
        let item_type = self.resolve_iterator_item_type(&iterator.resolved_type);

        let mut body_scope = self.current_scope.new_child();
        std::mem::swap(&mut self.current_scope, &mut body_scope);
        let pattern = self.analyze_pattern_with_type(&expr.pat, &item_type);
        let block = self.analyze_block(&expr.body);
        std::mem::swap(&mut self.current_scope, &mut body_scope);

        // Pop context after analysis.
        self.loop_label_stack.pop();
        self.loop_break_type_stack.pop();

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
    fn resolve_iterator_item_type(&self, iter_type: &ResolvedType<'id>) -> ResolvedType<'id> {
        // (Implementation remains the same as before)
        match iter_type {
            ResolvedType::Generic(g) if g.base.name == "Vec" => {
                if let Some(crate::semantic::GenericParam::Type(t)) = g.params.first() {
                    return t.clone();
                }
            }
            ResolvedType::Slice(element_type) | ResolvedType::Array { element_type, .. } => {
                return *element_type.clone();
            }
            _ => {}
        }
        if let ResolvedType::Named(named_type) = iter_type
            && let Some(symbol_info) = self.module.symbol_table.get(named_type.id) {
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
                            && let Some(item_type) = impl_info.associated_types.get("Item") {
                                return item_type.clone();
                            }
                    }
                }
            }
        ResolvedType::Unknown
    }
}
