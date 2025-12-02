//! # Semantic Analyzer: Method Call Analysis
//!
//! This module contains the implementation for analyzing `syn::Expr::MethodCall` variants.
//! It acts as the entry point and orchestrator, delegating the complex task of
//! method resolution to its sub-modules.

mod resolution;

use crate::semantic::{
    GenericParam, GenericType, NamedType, ResolvedExpression, ResolvedExpressionKind,
    ResolvedType, SemanticAnalyzer, SymbolId, SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a method call expression (`receiver.method(arg1, arg2)`).
    ///
    /// This function now orchestrates the method call analysis:
    /// 1.  Analyzes the receiver and argument expressions.
    /// 2.  Delegates to `self.resolve_method_call` to perform the complex lookup
    ///     and signature retrieval.
    /// 3.  Performs type checking based on the resolved signature.
    /// 4.  Constructs the final `ResolvedExpressionKind::MethodCall` IR node.
    pub fn analyze_expr_method_call(
        &mut self,
        expr: &syn::ExprMethodCall,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let receiver = Box::new(self.analyze_expr(&expr.receiver));
        let method_name = expr.method.to_string();
        let args: Vec<ResolvedExpression<'id>> =
            expr.args.iter().map(|arg| self.analyze_expr(arg)).collect();

        // Try to infer collection type parameters from method calls
        self.try_infer_collection_type(&receiver, &method_name, &args);

        // Resolve type arguments if present
        let type_args = if let Some(turbofish) = &expr.turbofish {
            turbofish
                .args
                .iter()
                .filter_map(|arg| match arg {
                    syn::GenericArgument::Type(ty) => Some(self.resolve_type(ty)),
                    _ => None,
                })
                .collect()
        } else {
            Vec::new()
        };

        // Try to determine return type from receiver type and method name
        let return_type = self.resolve_method_return_type(&receiver.resolved_type, &method_name);

        (
            ResolvedExpressionKind::MethodCall {
                receiver,
                method_name,
                args,
                type_args,
            },
            return_type,
        )
    }

    /// Try to infer collection type parameters from method calls like .insert(), .add()
    /// This updates the variable's type in the symbol table if we can infer the types.
    fn try_infer_collection_type(
        &mut self,
        receiver: &ResolvedExpression<'id>,
        method_name: &str,
        args: &[ResolvedExpression<'id>],
    ) {
        // Only handle insert/add methods
        if !matches!(method_name, "insert" | "add" | "push" | "push_back" | "push_front") {
            return;
        }

        // Get the variable ID from the receiver if it's a simple variable
        let var_id = match &receiver.kind {
            ResolvedExpressionKind::Variable(id) => *id,
            _ => return,
        };

        // Check if the variable has an Unknown type that needs inference
        let needs_inference = match &receiver.resolved_type {
            ResolvedType::Unknown => true,
            ResolvedType::Generic(g) => {
                // Check if any type params are Unknown
                g.params.iter().any(|p| matches!(p, GenericParam::Type(ResolvedType::Unknown)))
            }
            _ => false,
        };

        if !needs_inference {
            return;
        }

        // Get the variable info to determine the collection type
        let collection_name = if let Some(info) = self.module.symbol_table.get(var_id) {
            if let SymbolInfo::Variable { ty, .. } = info {
                match ty {
                    ResolvedType::Generic(g) => Some(g.base.name.clone()),
                    ResolvedType::Named(n) => Some(n.name.clone()),
                    _ => None,
                }
            } else {
                None
            }
        } else {
            None
        };

        // Infer types based on the method and arguments
        let inferred_type = match (collection_name.as_deref(), method_name, args.len()) {
            // HashSet/BTreeSet.insert(value) -> infer element type
            (Some(name @ ("HashSet" | "BTreeSet")), "insert" | "add", 1) => {
                let element_type = args[0].resolved_type.clone();
                Some(ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: name.to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![GenericParam::Type(element_type)],
                }))
            }
            // HashMap/BTreeMap.insert(key, value) -> infer key and value types
            (Some(name @ ("HashMap" | "BTreeMap")), "insert", 2) => {
                let key_type = args[0].resolved_type.clone();
                let value_type = args[1].resolved_type.clone();
                Some(ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: name.to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![
                        GenericParam::Type(key_type),
                        GenericParam::Type(value_type),
                    ],
                }))
            }
            // Vec/VecDeque.push(value) -> infer element type
            (Some(name @ ("Vec" | "VecDeque" | "LinkedList")), "push" | "push_back" | "push_front", 1) => {
                let element_type = args[0].resolved_type.clone();
                Some(ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: name.to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![GenericParam::Type(element_type)],
                }))
            }
            _ => None,
        };

        // Update the variable's type in the symbol table
        if let Some(new_type) = inferred_type {
            if let Some(info) = self.module.symbol_table.get_mut(var_id) {
                if let SymbolInfo::Variable { ty, .. } = info {
                    *ty = new_type;
                }
            }
        }
    }
}
