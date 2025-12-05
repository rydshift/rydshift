//! # Semantic Analyzer: Method Resolution
//!
//! This module contains the core logic for resolving a method call. It determines
//! which specific function (`impl` method or trait method) is being called based on
//! the receiver's type.

use crate::registry::MethodSig;
use crate::semantic::{NamedType, ResolvedType, SemanticAnalyzer, SymbolInfo};

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Resolves a method name on a given receiver type to its signature.
    ///
    /// This function implements Rust's method resolution order:
    /// 1.  **Inherent methods**: First, it checks for methods defined directly on the
    ///     type in an `impl MyType { ... }` block.
    /// 2.  **Trait methods**: If no inherent method is found, it searches through all
    ///     traits implemented by the type.
    /// 3.  **Auto-dereferencing**: If the method is still not found, it "dereferences"
    ///     the type (e.g., from `&String` to `String`, or `Box<T>` to `T`) and repeats
    ///     the search.
    ///
    /// # Returns
    /// A tuple containing the resolved parameter types and the return type of the method.
    /// Returns an empty signature if the method cannot be found.
    pub(super) fn resolve_method_call(
        &mut self,
        receiver_type: &ResolvedType<'id>,
        method_name: &str,
    ) -> (Vec<ResolvedType<'id>>, ResolvedType<'id>) {
        let mut current_type = receiver_type.clone();
        let mut depth = 0;
        const MAX_DEREF_DEPTH: usize = 16; // Prevent infinite loops

        loop {
            // Step 1: Check for inherent methods on the current type.
            if let Some(signature) = self.find_inherent_method(&current_type, method_name) {
                return signature;
            }

            // Step 2: Check for trait methods on the current type.
            if let Some(signature) = self.find_trait_method(&current_type, method_name) {
                return signature;
            }

            // Step 3: Check registry for stdlib/external methods.
            if let Some(signature) =
                self.find_registry_method(&current_type, receiver_type, method_name)
            {
                return signature;
            }

            // Step 4: Attempt to auto-dereference the type for the next iteration.
            if let Some(derefed_type) = self.get_dereferenced_type(&current_type) {
                current_type = derefed_type;
                depth += 1;
                if depth > MAX_DEREF_DEPTH {
                    break;
                }
            } else {
                // Can't dereference further, so the search ends.
                break;
            }
        }

        // No method found - return Unknown
        // The registry lookup should handle most stdlib methods now
        (vec![], ResolvedType::Unknown)
    }

    /// Searches for an inherent method on a given type by querying the symbol table.
    /// This function looks for `impl Type { ... }` blocks that were previously analyzed.
    fn find_inherent_method(
        &self,
        ty: &ResolvedType<'id>,
        method_name: &str,
    ) -> Option<(Vec<ResolvedType<'id>>, ResolvedType<'id>)> {
        let type_symbol_id = match ty {
            ResolvedType::Named(NamedType { id, .. }) => *id,
            // A full implementation would handle generics, primitives, etc.
            _ => return None,
        };

        // Look up the type's information in the symbol table.
        if let Some(SymbolInfo::Struct {
            inherent_methods, ..
        })
        | Some(SymbolInfo::Enum {
            inherent_methods, ..
        })
        | Some(SymbolInfo::Union {
            inherent_methods, ..
        }) = self.module().symbol_table.get(type_symbol_id)
        {
            // Find the method by name in the list of inherent methods.
            if let Some(method_id) = inherent_methods.get(method_name) {
                // If found, get the method's own symbol info to find its signature.
                if let Some(SymbolInfo::Function { signature, .. }) =
                    self.module().symbol_table.get(*method_id)
                {
                    return Some((
                        signature.param_types.clone(),
                        *signature.return_type.clone(),
                    ));
                }
            }
        }
        None
    }

    /// Searches for a method from a trait implemented by the type.
    /// This function queries the symbol table for `impl Trait for Type` blocks.
    fn find_trait_method(
        &self,
        ty: &ResolvedType<'id>,
        method_name: &str,
    ) -> Option<(Vec<ResolvedType<'id>>, ResolvedType<'id>)> {
        let type_symbol_id = match ty {
            ResolvedType::Named(NamedType { id, .. }) => *id,
            _ => return None,
        };

        // Look up the type's information.
        if let Some(SymbolInfo::Struct {
            implemented_traits, ..
        })
        | Some(SymbolInfo::Enum {
            implemented_traits, ..
        })
        | Some(SymbolInfo::Union {
            implemented_traits, ..
        }) = self.module().symbol_table.get(type_symbol_id)
        {
            // Iterate over all traits this type implements.
            for &trait_id_key in implemented_traits.keys() {
                // Look up the trait's definition.
                if let Some(SymbolInfo::Trait { method_signatures, .. }) =
                    self.module().symbol_table.get(trait_id_key)
                {
                    // Check if this trait contains the method we're looking for.
                    if let Some(signature) = method_signatures.get(method_name) {
                        return Some((
                            signature.param_types.clone(),
                            *signature.return_type.clone(),
                        ));
                    }
                }
            }
        }
        None
    }

    /// Searches for a method in the type registry (for stdlib and external types).
    ///
    /// This function queries the registry for method signatures and handles
    /// generic type parameter substitution (e.g., `Option<String>.unwrap()` returns `String`).
    ///
    /// # Arguments
    /// * `current_type` - The type being searched (may be dereferenced from original)
    /// * `original_receiver` - The original receiver type (for generic bindings)
    /// * `method_name` - The method name to find
    fn find_registry_method(
        &mut self,
        current_type: &ResolvedType<'id>,
        original_receiver: &ResolvedType<'id>,
        method_name: &str,
    ) -> Option<(Vec<ResolvedType<'id>>, ResolvedType<'id>)> {
        // Get the type path for registry lookup
        let type_path = Self::resolved_type_to_registry_path(current_type)?;

        // Try direct method lookup first (most efficient)
        let method_sig: Option<MethodSig> = {
            let registry = self.project.registry.as_ref()?;
            registry.find_method(&type_path, method_name).cloned()
        };

        // If direct lookup found a method, use it
        if let Some(sig) = method_sig {
            return self.convert_method_sig_to_types(sig, original_receiver);
        }

        // Fall back to checking all impls for the type
        // This catches methods from blanket impls or less common trait implementations
        let method_from_impls: Option<MethodSig> = {
            let registry = self.project.registry.as_ref()?;
            registry
                .get_impls(&type_path)
                .into_iter()
                .flat_map(|impl_def| impl_def.methods.iter())
                .find(|m| m.name == method_name)
                .cloned()
        };

        if let Some(sig) = method_from_impls {
            return self.convert_method_sig_to_types(sig, original_receiver);
        }

        None
    }

    /// Convert a MethodSig to parameter and return types with generic substitution
    fn convert_method_sig_to_types(
        &mut self,
        method_sig: MethodSig,
        original_receiver: &ResolvedType<'id>,
    ) -> Option<(Vec<ResolvedType<'id>>, ResolvedType<'id>)> {
        // Build generic bindings from the original receiver type
        // (e.g., for Option<String>, bindings = {"T" => String})
        let bindings = self.build_generic_bindings(original_receiver);

        // Convert parameter types with generic substitution
        let param_types: Vec<ResolvedType<'id>> = method_sig
            .inputs
            .iter()
            .filter(|(name, _)| name != "self") // Skip self parameter
            .map(|(_, ty)| self.substitute_generics_in_type_ref(ty, &bindings))
            .collect();

        // Convert return type with generic substitution
        let return_type = self.substitute_generics_in_type_ref(&method_sig.output, &bindings);

        Some((param_types, return_type))
    }
}
