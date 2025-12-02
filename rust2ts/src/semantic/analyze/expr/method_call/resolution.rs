//! # Semantic Analyzer: Method Resolution
//!
//! This module contains the core logic for resolving a method call. It determines
//! which specific function (`impl` method or trait method) is being called based on
//! the receiver's type.

use crate::semantic::{
    GenericParam, NamedType, PrimitiveType, ResolvedType, SemanticAnalyzer, SymbolInfo,
};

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

            // Step 3: Attempt to auto-dereference the type for the next iteration.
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

        // Default case if the method is not found after all searches.
        eprintln!(
            "Error: Could not resolve method '{}' on type {:?}.",
            method_name, receiver_type
        );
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
        }) = self.module.symbol_table.get(type_symbol_id)
        {
            // Find the method by name in the list of inherent methods.
            if let Some(method_id) = inherent_methods.get(method_name) {
                // If found, get the method's own symbol info to find its signature.
                if let Some(SymbolInfo::Function { signature, .. }) =
                    self.module.symbol_table.get(*method_id)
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
        }) = self.module.symbol_table.get(type_symbol_id)
        {
            // Iterate over all traits this type implements.
            for trait_id in implemented_traits.values() {
                // Look up the trait's definition.
                if let Some(SymbolInfo::Trait { methods, .. }) =
                    self.module.symbol_table.get(*trait_id)
                {
                    // Check if this trait contains the method we're looking for.
                    if let Some(method_id) = methods.get(method_name) {
                        if let Some(SymbolInfo::Function { signature, .. }) =
                            self.module.symbol_table.get(*method_id)
                        {
                            return Some((
                                signature.param_types.clone(),
                                *signature.return_type.clone(),
                            ));
                        }
                    }
                }
            }
        }
        None
    }

    /// Gets the type that results from a single dereference operation,
    /// implementing the logic for `Deref` coercion.
    fn get_dereferenced_type(&self, ty: &ResolvedType<'id>) -> Option<ResolvedType<'id>> {
        match ty {
            // `&T` or `&mut T` dereferences to `T`.
            ResolvedType::Reference(r) => Some(*r.element_type.clone()),

            // Handle smart pointers from the standard library.
            ResolvedType::Generic(g) => {
                match g.base.name.as_str() {
                    // `Box<T>`, `Rc<T>`, `Arc<T>` all dereference to `T`.
                    "Box" | "Rc" | "Arc" => {
                        if let Some(GenericParam::Type(inner_type)) = g.params.first() {
                            Some(inner_type.clone())
                        } else {
                            None
                        }
                    }
                    // `Vec<T>` dereferences to `&[T]` (a slice).
                    "Vec" => {
                        if let Some(GenericParam::Type(inner_type)) = g.params.first() {
                            Some(ResolvedType::Slice(Box::new(inner_type.clone())))
                        } else {
                            None
                        }
                    }
                    _ => None,
                }
            }

            // `String` dereferences to `&str`. For our IR, this is a slice of characters.
            ResolvedType::Primitive(PrimitiveType::String) => Some(ResolvedType::Slice(Box::new(
                ResolvedType::Primitive(PrimitiveType::Char),
            ))),

            // Other types do not dereference by default.
            _ => None,
        }
    }
}
