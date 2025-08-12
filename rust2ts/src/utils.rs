use syn::{Type, Visibility};

pub fn get_visibility(vis: &Visibility) -> &str {
    match vis {
        Visibility::Public(_) => "export ",
        _ => "",
    }
}

pub fn is_option_type(ty: &Type) -> bool {
    match ty {
        Type::Path(path) => {
            if let Some(segment) = path.path.segments.last() {
                segment.ident == "Option"
            } else {
                false
            }
        }
        _ => false,
    }
}

pub fn is_result_type(ty: &Type) -> bool {
    match ty {
        Type::Path(path) => {
            if let Some(segment) = path.path.segments.last() {
                segment.ident == "Result"
            } else {
                false
            }
        }
        _ => false,
    }
}

pub enum TypeKind {
    String,
    Char,
    Bool,
    Unit,
    F32,
    F64,
    I8,
    I16,
    I32,
    I64,
    I128,
    Isize,
    U8,
    U16,
    U32,
    U64,
    U128,
    Usize,
    Tuple(Vec<TypeKind>),
    Struct(Vec<(String, TypeKind)>),
    Option(Box<TypeKind>),
    Vec(Box<TypeKind>),
    HashMap(Box<TypeKind>, Box<TypeKind>),
    BTreeMap(Box<TypeKind>, Box<TypeKind>),
    Other(String),
}

impl TypeKind {
    pub fn parse_syn_ty(ty: &Type) -> TypeKind {
        use quote::ToTokens;

        let result = match ty {
            // Path types (most common - String, Vec<T>, custom types, etc.)
            Type::Path(tp) => Self::handle_type_path(tp),

            // Tuple types - (T1, T2, ...) or unit ()
            Type::Tuple(t) => Self::handle_tuple(t),

            // [T] -> treat as Vec<T>
            Type::Slice(s) => TypeKind::Vec(Box::new(Self::parse_syn_ty(&s.elem))),

            // [T; N] -> treat as Vec<T> (ignore size)
            Type::Array(arr) => TypeKind::Vec(Box::new(Self::parse_syn_ty(&arr.elem))),

            // &T or &mut T -> parse inner type
            Type::Reference(r) => Self::parse_syn_ty(&r.elem),

            // *const T or *mut T -> parse inner type
            Type::Ptr(p) => Self::parse_syn_ty(&p.elem),

            // (T) -> unwrap parentheses
            Type::Paren(p) => Self::parse_syn_ty(&p.elem),

            // Group tokens -> unwrap
            Type::Group(g) => Self::parse_syn_ty(&g.elem),

            // impl Trait -> fallback to string
            Type::ImplTrait(it) => TypeKind::Other(it.to_token_stream().to_string()),

            // dyn Trait -> fallback to string
            Type::TraitObject(to) => TypeKind::Other(to.to_token_stream().to_string()),

            // fn(...) -> ... -> fallback to string
            Type::BareFn(f) => TypeKind::Other(f.to_token_stream().to_string()),

            // _ (infer) -> fallback to string
            Type::Infer(i) => TypeKind::Other(i.to_token_stream().to_string()),

            // ! (never) -> fallback to string
            Type::Never(n) => TypeKind::Other(n.to_token_stream().to_string()),

            // type_macro!(...) -> fallback to string
            Type::Macro(m) => TypeKind::Other(m.to_token_stream().to_string()),

            // Verbatim tokens from macro expansion -> fallback to string
            Type::Verbatim(ts) => TypeKind::Other(ts.to_string()),

            // Future-proofing for new syn variants
            _ => TypeKind::Other(ty.to_token_stream().to_string()),
        };

        result
    }

    fn handle_tuple(t: &syn::TypeTuple) -> TypeKind {
        if t.elems.is_empty() {
            // Unit type ()
            TypeKind::Unit
        } else {
            let elems = t.elems.iter().map(Self::parse_syn_ty).collect();
            TypeKind::Tuple(elems)
        }
    }

    fn handle_type_path(tp: &syn::TypePath) -> TypeKind {
        use quote::ToTokens;

        // If qualified self type (e.g., <T as Trait>::Assoc), fallback
        if tp.qself.is_some() {
            return TypeKind::Other(tp.to_token_stream().to_string());
        }

        // Get the last segment (works for both `String` and `std::string::String`)
        let last = match tp.path.segments.last() {
            Some(s) => s,
            None => return TypeKind::Other(tp.to_token_stream().to_string()),
        };

        let ident = last.ident.to_string();

        // Handle generic types with angle brackets
        if let syn::PathArguments::AngleBracketed(args) = &last.arguments {
            // Extract only type arguments (ignore lifetimes and const generics)
            let type_args: Vec<_> = args
                .args
                .iter()
                .filter_map(|ga| match ga {
                    syn::GenericArgument::Type(t) => Some(t),
                    _ => None,
                })
                .collect();

            match ident.as_str() {
                "Option" if type_args.len() == 1 => {
                    return TypeKind::Option(Box::new(Self::parse_syn_ty(type_args[0])));
                }
                "Vec" if type_args.len() == 1 => {
                    return TypeKind::Vec(Box::new(Self::parse_syn_ty(type_args[0])));
                }
                "HashMap" if type_args.len() == 2 => {
                    return TypeKind::HashMap(
                        Box::new(Self::parse_syn_ty(type_args[0])),
                        Box::new(Self::parse_syn_ty(type_args[1])),
                    );
                }
                "BTreeMap" if type_args.len() == 2 => {
                    return TypeKind::BTreeMap(
                        Box::new(Self::parse_syn_ty(type_args[0])),
                        Box::new(Self::parse_syn_ty(type_args[1])),
                    );
                }
                _ => {
                    // Unknown generic type, fall through to check if it's a known non-generic
                }
            }
        }

        // Match known types without generics
        match ident.as_str() {
            "String" | "str" => TypeKind::String,
            "char" => TypeKind::Char,
            "bool" => TypeKind::Bool,
            "f32" => TypeKind::F32,
            "f64" => TypeKind::F64,
            "i8" => TypeKind::I8,
            "i16" => TypeKind::I16,
            "i32" => TypeKind::I32,
            "i64" => TypeKind::I64,
            "i128" => TypeKind::I128,
            "isize" => TypeKind::Isize,
            "u8" => TypeKind::U8,
            "u16" => TypeKind::U16,
            "u32" => TypeKind::U32,
            "u64" => TypeKind::U64,
            "u128" => TypeKind::U128,
            "usize" => TypeKind::Usize,
            _ => {
                // Unknown type - store as Other
                let type_str = tp.to_token_stream().to_string();
                TypeKind::Other(type_str)
            }
        }
    }
}
