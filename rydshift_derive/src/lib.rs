//! Derive macros for the rydshift semantic analyzer.
//!
//! This crate provides derive macros that generate trait implementations
//! for gathering semantic information from AST types.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{
    Data, DeriveInput, Fields, GenericArgument, GenericParam, Ident, PathArguments, Type, TypePath,
    parse_macro_input,
};

/// Derives the `SemanticInfo` trait for structs and enums.
///
/// This macro generates implementations that allow the semantic analyzer
/// to introspect types at runtime, gathering information such as:
/// - Field names and types (for structs)
/// - Variant names and their field types (for enums)
/// - Nested `SymbolId` and `ResolvedType` values
/// - Child expressions and blocks for tree traversal
///
/// # Example
///
/// ```ignore
/// #[derive(SemanticInfo)]
/// pub struct ResolvedExpression<'id> {
///     pub kind: ResolvedExpressionKind<'id>,
///     pub resolved_type: ResolvedType<'id>,
/// }
/// ```
#[proc_macro_derive(SemanticInfo, attributes(semantic))]
pub fn derive_semantic_info(input: TokenStream) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);

    let expanded = match &input.data {
        Data::Struct(data) => impl_semantic_info_struct(&input, data),
        Data::Enum(data) => impl_semantic_info_enum(&input, data),
        Data::Union(_) => {
            syn::Error::new_spanned(&input, "SemanticInfo cannot be derived for unions")
                .to_compile_error()
        }
    };

    TokenStream::from(expanded)
}

fn impl_semantic_info_struct(input: &DeriveInput, data: &syn::DataStruct) -> TokenStream2 {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // Extract lifetime if present
    let lifetime = input.generics.params.iter().find_map(|p| {
        if let GenericParam::Lifetime(lt) = p {
            Some(&lt.lifetime)
        } else {
            None
        }
    });

    // Create the trait lifetime parameter - use the type's lifetime if present, otherwise use 'static
    let trait_lifetime = match lifetime {
        Some(lt) => quote! { #lt },
        None => quote! { 'static },
    };

    let field_info = generate_field_info(&data.fields);
    let symbol_ids = generate_symbol_id_collectors(&data.fields);
    let resolved_types = generate_resolved_type_collectors(&data.fields);
    let child_exprs = generate_child_expr_collectors(&data.fields);
    let child_blocks = generate_child_block_collectors(&data.fields);

    quote! {
        impl #impl_generics crate::semantic::SemanticInfo<#trait_lifetime> for #name #ty_generics #where_clause {
            fn type_name(&self) -> &'static str {
                stringify!(#name)
            }

            fn field_names(&self) -> &'static [&'static str] {
                #field_info
            }

            fn symbol_ids(&self) -> Vec<crate::semantic::SymbolId> {
                let mut ids = Vec::new();
                #symbol_ids
                ids
            }

            fn resolved_types(&self) -> Vec<&crate::semantic::ResolvedType<#trait_lifetime>> {
                let mut types = Vec::new();
                #resolved_types
                types
            }

            fn child_expressions(&self) -> Vec<&crate::semantic::ResolvedExpression<#trait_lifetime>> {
                let mut exprs = Vec::new();
                #child_exprs
                exprs
            }

            fn child_blocks(&self) -> Vec<&crate::semantic::ResolvedBlock<#trait_lifetime>> {
                let mut blocks = Vec::new();
                #child_blocks
                blocks
            }
        }
    }
}

fn impl_semantic_info_enum(input: &DeriveInput, data: &syn::DataEnum) -> TokenStream2 {
    let name = &input.ident;
    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();

    // Extract lifetime if present
    let lifetime = input.generics.params.iter().find_map(|p| {
        if let GenericParam::Lifetime(lt) = p {
            Some(&lt.lifetime)
        } else {
            None
        }
    });

    // Create the trait lifetime parameter - use the type's lifetime if present, otherwise use 'static
    let trait_lifetime = match lifetime {
        Some(lt) => quote! { #lt },
        None => quote! { 'static },
    };

    let variant_names: Vec<_> = data.variants.iter().map(|v| &v.ident).collect();

    let type_name_arms = generate_enum_type_name_arms(name, &data.variants);
    let field_names_arms = generate_enum_field_names_arms(name, &data.variants);
    let symbol_ids_arms = generate_enum_symbol_ids_arms(name, &data.variants);
    let resolved_types_arms = generate_enum_resolved_types_arms(name, &data.variants);
    let child_exprs_arms = generate_enum_child_exprs_arms(name, &data.variants);
    let child_blocks_arms = generate_enum_child_blocks_arms(name, &data.variants);

    let variant_name_strings: Vec<_> = variant_names.iter().map(|v| v.to_string()).collect();

    quote! {
        impl #impl_generics crate::semantic::SemanticInfo<#trait_lifetime> for #name #ty_generics #where_clause {
            fn type_name(&self) -> &'static str {
                match self {
                    #type_name_arms
                }
            }

            fn field_names(&self) -> &'static [&'static str] {
                match self {
                    #field_names_arms
                }
            }

            fn symbol_ids(&self) -> Vec<crate::semantic::SymbolId> {
                let mut ids = Vec::new();
                match self {
                    #symbol_ids_arms
                }
                ids
            }

            fn resolved_types(&self) -> Vec<&crate::semantic::ResolvedType<#trait_lifetime>> {
                let mut types = Vec::new();
                match self {
                    #resolved_types_arms
                }
                types
            }

            fn child_expressions(&self) -> Vec<&crate::semantic::ResolvedExpression<#trait_lifetime>> {
                let mut exprs = Vec::new();
                match self {
                    #child_exprs_arms
                }
                exprs
            }

            fn child_blocks(&self) -> Vec<&crate::semantic::ResolvedBlock<#trait_lifetime>> {
                let mut blocks = Vec::new();
                match self {
                    #child_blocks_arms
                }
                blocks
            }

            fn variant_names() -> &'static [&'static str] {
                &[#(#variant_name_strings),*]
            }
        }
    }
}

fn generate_field_info(fields: &Fields) -> TokenStream2 {
    match fields {
        Fields::Named(named) => {
            let names: Vec<_> = named
                .named
                .iter()
                .filter_map(|f| f.ident.as_ref().map(|i| i.to_string()))
                .collect();
            quote! { &[#(#names),*] }
        }
        Fields::Unnamed(unnamed) => {
            let indices: Vec<_> = (0..unnamed.unnamed.len())
                .map(|i| format!("{}", i))
                .collect();
            quote! { &[#(#indices),*] }
        }
        Fields::Unit => quote! { &[] },
    }
}

fn generate_symbol_id_collectors(fields: &Fields) -> TokenStream2 {
    let collectors: Vec<TokenStream2> = match fields {
        Fields::Named(named) => named
            .named
            .iter()
            .filter_map(|f| {
                let field_name = f.ident.as_ref()?;
                let ty = &f.ty;
                symbol_id_collector_for_type(quote!(self.#field_name), ty)
            })
            .collect(),
        Fields::Unnamed(unnamed) => unnamed
            .unnamed
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let idx = syn::Index::from(i);
                let ty = &f.ty;
                symbol_id_collector_for_type(quote!(self.#idx), ty)
            })
            .collect(),
        Fields::Unit => vec![],
    };

    quote! { #(#collectors)* }
}

fn symbol_id_collector_for_type(accessor: TokenStream2, ty: &Type) -> Option<TokenStream2> {
    if is_symbol_id_type(ty) {
        Some(quote! { ids.push(#accessor); })
    } else if is_option_of(ty, is_symbol_id_type) {
        Some(quote! {
            if let Some(id) = #accessor {
                ids.push(id);
            }
        })
    } else if is_vec_of(ty, is_symbol_id_type) {
        Some(quote! { ids.extend(#accessor.iter().copied()); })
    } else {
        None
    }
}

fn generate_resolved_type_collectors(fields: &Fields) -> TokenStream2 {
    let collectors: Vec<TokenStream2> = match fields {
        Fields::Named(named) => named
            .named
            .iter()
            .filter_map(|f| {
                let field_name = f.ident.as_ref()?;
                let ty = &f.ty;
                resolved_type_collector_for_type(quote!(self.#field_name), ty)
            })
            .collect(),
        Fields::Unnamed(unnamed) => unnamed
            .unnamed
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let idx = syn::Index::from(i);
                let ty = &f.ty;
                resolved_type_collector_for_type(quote!(self.#idx), ty)
            })
            .collect(),
        Fields::Unit => vec![],
    };

    quote! { #(#collectors)* }
}

fn resolved_type_collector_for_type(accessor: TokenStream2, ty: &Type) -> Option<TokenStream2> {
    if is_resolved_type(ty) || is_box_of(ty, is_resolved_type) {
        Some(quote! { types.push(&#accessor); })
    } else if is_option_of(ty, is_resolved_type) {
        Some(quote! {
            if let Some(ref t) = #accessor {
                types.push(t);
            }
        })
    } else if is_vec_of(ty, is_resolved_type) {
        Some(quote! { types.extend(#accessor.iter()); })
    } else {
        None
    }
}

fn generate_child_expr_collectors(fields: &Fields) -> TokenStream2 {
    let collectors: Vec<TokenStream2> = match fields {
        Fields::Named(named) => named
            .named
            .iter()
            .filter_map(|f| {
                let field_name = f.ident.as_ref()?;
                let ty = &f.ty;
                child_expr_collector_for_type(quote!(self.#field_name), ty)
            })
            .collect(),
        Fields::Unnamed(unnamed) => unnamed
            .unnamed
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let idx = syn::Index::from(i);
                let ty = &f.ty;
                child_expr_collector_for_type(quote!(self.#idx), ty)
            })
            .collect(),
        Fields::Unit => vec![],
    };

    quote! { #(#collectors)* }
}

fn child_expr_collector_for_type(accessor: TokenStream2, ty: &Type) -> Option<TokenStream2> {
    if is_resolved_expression(ty) || is_box_of(ty, is_resolved_expression) {
        Some(quote! { exprs.push(&#accessor); })
    } else if is_option_box_of(ty, is_resolved_expression) {
        Some(quote! {
            if let Some(ref e) = #accessor {
                exprs.push(e);
            }
        })
    } else if is_vec_of(ty, is_resolved_expression) {
        Some(quote! { exprs.extend(#accessor.iter()); })
    } else {
        None
    }
}

fn generate_child_block_collectors(fields: &Fields) -> TokenStream2 {
    let collectors: Vec<TokenStream2> = match fields {
        Fields::Named(named) => named
            .named
            .iter()
            .filter_map(|f| {
                let field_name = f.ident.as_ref()?;
                let ty = &f.ty;
                child_block_collector_for_type(quote!(self.#field_name), ty)
            })
            .collect(),
        Fields::Unnamed(unnamed) => unnamed
            .unnamed
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                let idx = syn::Index::from(i);
                let ty = &f.ty;
                child_block_collector_for_type(quote!(self.#idx), ty)
            })
            .collect(),
        Fields::Unit => vec![],
    };

    quote! { #(#collectors)* }
}

fn child_block_collector_for_type(accessor: TokenStream2, ty: &Type) -> Option<TokenStream2> {
    if is_resolved_block(ty) {
        Some(quote! { blocks.push(&#accessor); })
    } else if is_option_of(ty, is_resolved_block) {
        Some(quote! {
            if let Some(ref b) = #accessor {
                blocks.push(b);
            }
        })
    } else {
        None
    }
}

// --- Enum arm generators ---

fn generate_enum_type_name_arms(
    enum_name: &Ident,
    variants: &syn::punctuated::Punctuated<syn::Variant, syn::token::Comma>,
) -> TokenStream2 {
    let arms: Vec<_> = variants
        .iter()
        .map(|v| {
            let variant_name = &v.ident;
            let variant_string = format!("{}::{}", enum_name, variant_name);
            let pattern = match &v.fields {
                Fields::Named(_) => quote! { #enum_name::#variant_name { .. } },
                Fields::Unnamed(_) => quote! { #enum_name::#variant_name(..) },
                Fields::Unit => quote! { #enum_name::#variant_name },
            };
            quote! { #pattern => #variant_string, }
        })
        .collect();

    quote! { #(#arms)* }
}

fn generate_enum_field_names_arms(
    enum_name: &Ident,
    variants: &syn::punctuated::Punctuated<syn::Variant, syn::token::Comma>,
) -> TokenStream2 {
    let arms: Vec<_> = variants
        .iter()
        .map(|v| {
            let variant_name = &v.ident;
            let field_info = generate_field_info(&v.fields);
            let pattern = match &v.fields {
                Fields::Named(_) => quote! { #enum_name::#variant_name { .. } },
                Fields::Unnamed(_) => quote! { #enum_name::#variant_name(..) },
                Fields::Unit => quote! { #enum_name::#variant_name },
            };
            quote! { #pattern => #field_info, }
        })
        .collect();

    quote! { #(#arms)* }
}

fn generate_enum_symbol_ids_arms(
    enum_name: &Ident,
    variants: &syn::punctuated::Punctuated<syn::Variant, syn::token::Comma>,
) -> TokenStream2 {
    let arms: Vec<_> = variants
        .iter()
        .map(|v| {
            let variant_name = &v.ident;
            let (pattern, collectors) = match &v.fields {
                Fields::Named(named) => {
                    let field_names: Vec<_> = named
                        .named
                        .iter()
                        .filter_map(|f| f.ident.as_ref())
                        .collect();
                    let collectors: Vec<_> = named
                        .named
                        .iter()
                        .filter_map(|f| {
                            let field_name = f.ident.as_ref()?;
                            symbol_id_collector_for_type(quote!(#field_name), &f.ty)
                        })
                        .collect();
                    (
                        quote! { #enum_name::#variant_name { #(#field_names),* } },
                        quote! { #(#collectors)* },
                    )
                }
                Fields::Unnamed(unnamed) => {
                    let field_names: Vec<_> = (0..unnamed.unnamed.len())
                        .map(|i| format_ident!("f{}", i))
                        .collect();
                    let collectors: Vec<_> = unnamed
                        .unnamed
                        .iter()
                        .enumerate()
                        .filter_map(|(i, f)| {
                            let field_name = format_ident!("f{}", i);
                            symbol_id_collector_for_type(quote!(#field_name), &f.ty)
                        })
                        .collect();
                    (
                        quote! { #enum_name::#variant_name(#(#field_names),*) },
                        quote! { #(#collectors)* },
                    )
                }
                Fields::Unit => (quote! { #enum_name::#variant_name }, quote! {}),
            };
            quote! { #pattern => { #collectors } }
        })
        .collect();

    quote! { #(#arms)* }
}

fn generate_enum_resolved_types_arms(
    enum_name: &Ident,
    variants: &syn::punctuated::Punctuated<syn::Variant, syn::token::Comma>,
) -> TokenStream2 {
    let arms: Vec<_> = variants
        .iter()
        .map(|v| {
            let variant_name = &v.ident;
            let (pattern, collectors) = match &v.fields {
                Fields::Named(named) => {
                    let field_names: Vec<_> = named
                        .named
                        .iter()
                        .filter_map(|f| f.ident.as_ref())
                        .collect();
                    let collectors: Vec<_> = named
                        .named
                        .iter()
                        .filter_map(|f| {
                            let field_name = f.ident.as_ref()?;
                            resolved_type_collector_for_type(quote!(#field_name), &f.ty)
                        })
                        .collect();
                    (
                        quote! { #enum_name::#variant_name { #(#field_names),* } },
                        quote! { #(#collectors)* },
                    )
                }
                Fields::Unnamed(unnamed) => {
                    let field_names: Vec<_> = (0..unnamed.unnamed.len())
                        .map(|i| format_ident!("f{}", i))
                        .collect();
                    let collectors: Vec<_> = unnamed
                        .unnamed
                        .iter()
                        .enumerate()
                        .filter_map(|(i, f)| {
                            let field_name = format_ident!("f{}", i);
                            resolved_type_collector_for_type(quote!(#field_name), &f.ty)
                        })
                        .collect();
                    (
                        quote! { #enum_name::#variant_name(#(#field_names),*) },
                        quote! { #(#collectors)* },
                    )
                }
                Fields::Unit => (quote! { #enum_name::#variant_name }, quote! {}),
            };
            quote! { #pattern => { #collectors } }
        })
        .collect();

    quote! { #(#arms)* }
}

fn generate_enum_child_exprs_arms(
    enum_name: &Ident,
    variants: &syn::punctuated::Punctuated<syn::Variant, syn::token::Comma>,
) -> TokenStream2 {
    let arms: Vec<_> = variants
        .iter()
        .map(|v| {
            let variant_name = &v.ident;
            let (pattern, collectors) = match &v.fields {
                Fields::Named(named) => {
                    let field_names: Vec<_> = named
                        .named
                        .iter()
                        .filter_map(|f| f.ident.as_ref())
                        .collect();
                    let collectors: Vec<_> = named
                        .named
                        .iter()
                        .filter_map(|f| {
                            let field_name = f.ident.as_ref()?;
                            child_expr_collector_for_type(quote!(#field_name), &f.ty)
                        })
                        .collect();
                    (
                        quote! { #enum_name::#variant_name { #(#field_names),* } },
                        quote! { #(#collectors)* },
                    )
                }
                Fields::Unnamed(unnamed) => {
                    let field_names: Vec<_> = (0..unnamed.unnamed.len())
                        .map(|i| format_ident!("f{}", i))
                        .collect();
                    let collectors: Vec<_> = unnamed
                        .unnamed
                        .iter()
                        .enumerate()
                        .filter_map(|(i, f)| {
                            let field_name = format_ident!("f{}", i);
                            child_expr_collector_for_type(quote!(#field_name), &f.ty)
                        })
                        .collect();
                    (
                        quote! { #enum_name::#variant_name(#(#field_names),*) },
                        quote! { #(#collectors)* },
                    )
                }
                Fields::Unit => (quote! { #enum_name::#variant_name }, quote! {}),
            };
            quote! { #pattern => { #collectors } }
        })
        .collect();

    quote! { #(#arms)* }
}

fn generate_enum_child_blocks_arms(
    enum_name: &Ident,
    variants: &syn::punctuated::Punctuated<syn::Variant, syn::token::Comma>,
) -> TokenStream2 {
    let arms: Vec<_> = variants
        .iter()
        .map(|v| {
            let variant_name = &v.ident;
            let (pattern, collectors) = match &v.fields {
                Fields::Named(named) => {
                    let field_names: Vec<_> = named
                        .named
                        .iter()
                        .filter_map(|f| f.ident.as_ref())
                        .collect();
                    let collectors: Vec<_> = named
                        .named
                        .iter()
                        .filter_map(|f| {
                            let field_name = f.ident.as_ref()?;
                            child_block_collector_for_type(quote!(#field_name), &f.ty)
                        })
                        .collect();
                    (
                        quote! { #enum_name::#variant_name { #(#field_names),* } },
                        quote! { #(#collectors)* },
                    )
                }
                Fields::Unnamed(unnamed) => {
                    let field_names: Vec<_> = (0..unnamed.unnamed.len())
                        .map(|i| format_ident!("f{}", i))
                        .collect();
                    let collectors: Vec<_> = unnamed
                        .unnamed
                        .iter()
                        .enumerate()
                        .filter_map(|(i, f)| {
                            let field_name = format_ident!("f{}", i);
                            child_block_collector_for_type(quote!(#field_name), &f.ty)
                        })
                        .collect();
                    (
                        quote! { #enum_name::#variant_name(#(#field_names),*) },
                        quote! { #(#collectors)* },
                    )
                }
                Fields::Unit => (quote! { #enum_name::#variant_name }, quote! {}),
            };
            quote! { #pattern => { #collectors } }
        })
        .collect();

    quote! { #(#arms)* }
}

// --- Type checking helpers ---

fn is_symbol_id_type(ty: &Type) -> bool {
    matches_type_name(ty, "SymbolId")
}

fn is_resolved_type(ty: &Type) -> bool {
    matches_type_name(ty, "ResolvedType")
}

fn is_resolved_expression(ty: &Type) -> bool {
    matches_type_name(ty, "ResolvedExpression")
}

fn is_resolved_block(ty: &Type) -> bool {
    matches_type_name(ty, "ResolvedBlock")
}

fn matches_type_name(ty: &Type, name: &str) -> bool {
    if let Type::Path(TypePath { path, .. }) = ty {
        path.segments.last().is_some_and(|seg| seg.ident == name)
    } else {
        false
    }
}

fn is_box_of(ty: &Type, predicate: fn(&Type) -> bool) -> bool {
    if let Type::Path(TypePath { path, .. }) = ty
        && let Some(seg) = path.segments.last()
        && seg.ident == "Box"
        && let PathArguments::AngleBracketed(args) = &seg.arguments
        && let Some(GenericArgument::Type(inner)) = args.args.first()
    {
        return predicate(inner);
    }
    false
}

fn is_option_of(ty: &Type, predicate: fn(&Type) -> bool) -> bool {
    if let Type::Path(TypePath { path, .. }) = ty
        && let Some(seg) = path.segments.last()
        && seg.ident == "Option"
        && let PathArguments::AngleBracketed(args) = &seg.arguments
        && let Some(GenericArgument::Type(inner)) = args.args.first()
    {
        return predicate(inner) || is_box_of(inner, predicate);
    }
    false
}

fn is_option_box_of(ty: &Type, predicate: fn(&Type) -> bool) -> bool {
    if let Type::Path(TypePath { path, .. }) = ty
        && let Some(seg) = path.segments.last()
        && seg.ident == "Option"
        && let PathArguments::AngleBracketed(args) = &seg.arguments
        && let Some(GenericArgument::Type(inner)) = args.args.first()
    {
        return is_box_of(inner, predicate);
    }
    false
}

fn is_vec_of(ty: &Type, predicate: fn(&Type) -> bool) -> bool {
    if let Type::Path(TypePath { path, .. }) = ty
        && let Some(seg) = path.segments.last()
        && seg.ident == "Vec"
        && let PathArguments::AngleBracketed(args) = &seg.arguments
        && let Some(GenericArgument::Type(inner)) = args.args.first()
    {
        return predicate(inner);
    }
    false
}
