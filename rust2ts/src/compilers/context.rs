use bon::Builder;
use std::collections::{HashMap, HashSet};

/// Global compiler context that maintains state across all compilation stages
#[derive(Clone, Builder)]
pub struct CompilerContext {
    /// Type mappings from Rust to TypeScript

    #[builder(default)]
    pub type_mappings: HashMap<String, String>,

    /// Current type context (e.g., when compiling methods of a specific type)
    pub current_type_context: Option<String>,

    /// Set of structs that have class definitions
    #[builder(default)]
    pub structs_with_classes: HashSet<String>,

    /// Current function/method context for handling returns
    pub current_function_context: Option<FunctionContext>,

    /// Tracks if we're in a constructor context
    #[builder(default = false)]
    pub in_constructor: bool,

    /// Import statements collected during compilation
    #[builder(default)]
    pub imports: Vec<String>,
}

#[derive(Clone)]
pub struct FunctionContext {
    pub name: String,
    pub return_type: String,
    pub is_async: bool,
}

impl CompilerContext {
    pub fn new() -> Self {
        let mut type_mappings = HashMap::new();

        // Basic type mappings
        type_mappings.insert("i8".to_string(), "number".to_string());
        type_mappings.insert("i16".to_string(), "number".to_string());
        type_mappings.insert("i32".to_string(), "number".to_string());
        type_mappings.insert("i64".to_string(), "bigint".to_string());
        type_mappings.insert("i128".to_string(), "bigint".to_string());
        type_mappings.insert("isize".to_string(), "number".to_string());

        type_mappings.insert("u8".to_string(), "number".to_string());
        type_mappings.insert("u16".to_string(), "number".to_string());
        type_mappings.insert("u32".to_string(), "number".to_string());
        type_mappings.insert("u64".to_string(), "bigint".to_string());
        type_mappings.insert("u128".to_string(), "bigint".to_string());
        type_mappings.insert("usize".to_string(), "number".to_string());

        type_mappings.insert("f32".to_string(), "number".to_string());
        type_mappings.insert("f64".to_string(), "number".to_string());

        type_mappings.insert("bool".to_string(), "boolean".to_string());
        type_mappings.insert("char".to_string(), "string".to_string());
        type_mappings.insert("str".to_string(), "string".to_string());
        type_mappings.insert("String".to_string(), "string".to_string());

        type_mappings.insert("()".to_string(), "void".to_string());

        CompilerContext {
            type_mappings,
            current_type_context: None,
            structs_with_classes: HashSet::new(),
            current_function_context: None,
            in_constructor: false,
            imports: Vec::new(),
        }
    }

    /// Create a new context for compiling within a type (e.g., impl block)
    pub fn with_type_context(&self, type_name: String) -> Self {
        let mut ctx = self.clone();
        ctx.current_type_context = Some(type_name);
        ctx
    }

    /// Create a new context for compiling within a function
    pub fn with_function_context(&self, name: String, return_type: String) -> Self {
        let mut ctx = self.clone();
        ctx.current_function_context = Some(FunctionContext {
            name,
            return_type,
            is_async: false,
        });
        ctx
    }

    /// Create a new context for compiling a constructor
    pub fn with_constructor_context(&self) -> Self {
        let mut ctx = self.clone();
        ctx.in_constructor = true;
        ctx
    }
}

/// Trait for shared utility methods
pub trait CompilerUtils {
    fn to_camel_case(&self, snake_case: &str) -> String {
        use convert_case::{Case, Casing};

        // Don't convert single letters or very short identifiers
        if snake_case.len() <= 2 {
            return snake_case.to_string();
        }

        // Don't convert if it's already camelCase
        if snake_case
            .chars()
            .next()
            .map_or(false, |c| c.is_lowercase())
            && snake_case.chars().any(|c| c.is_uppercase())
            && !snake_case.contains('_')
        {
            return snake_case.to_string();
        }

        // Don't convert if it doesn't contain underscores
        if !snake_case.contains('_') {
            return snake_case.to_string();
        }

        snake_case.to_case(Case::Camel)
    }
}
