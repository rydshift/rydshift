//! The name a type's drop is written under, which tells apart the drops of one generic type at
//! different arguments.

use rydshift_ir::host::HostType;
use rydshift_ir::host::web::{WebClass, WebType};
use rydshift_ir::types::{ArrayLength, Type};

use crate::TsCodegen;

impl TsCodegen<'_, '_> {
    pub(super) fn drop_type_name(&self, ty: &Type) -> String {
        match ty {
            Type::Adt(symbol, arguments, _) => {
                let name = self
                    .krate
                    .symbols
                    .get(*symbol)
                    .map_or_else(|| "unknown".to_string(), |symbol| symbol.name.clone());
                self.applied_drop_type_name(name, self.adt_type_arguments(*symbol, arguments))
            }
            Type::Std(std_type, arguments) => {
                self.applied_drop_type_name(format!("{std_type:?}"), arguments)
            }
            Type::Tuple(fields) => format!(
                "({})",
                fields
                    .iter()
                    .map(|field| self.drop_type_name(field))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            Type::Array { element, length } => {
                let length = match length {
                    ArrayLength::Constant(length) => length.to_string(),
                    ArrayLength::Parameter(parameter) => parameter.name.clone(),
                    ArrayLength::Computed(computed) => computed.key.clone(),
                };
                format!("[{}; {length}]", self.drop_type_name(element))
            }
            Type::Slice(element) => format!("[{}]", self.drop_type_name(element)),
            Type::Reference { mutable, pointee } => format!(
                "&{}{}",
                if *mutable { "mut " } else { "" },
                self.drop_type_name(pointee)
            ),
            Type::RawPointer { mutable, pointee } => format!(
                "*{} {}",
                if *mutable { "mut" } else { "const" },
                self.drop_type_name(pointee)
            ),
            Type::Parameter(parameter) => parameter.name.clone(),
            Type::Unit => "()".to_string(),
            Type::Never => "!".to_string(),
            Type::Bool => "bool".to_string(),
            Type::Char => "char".to_string(),
            Type::Str => "str".to_string(),
            Type::Int(int) => format!("{int:?}").to_lowercase(),
            Type::Float(float) => format!("{float:?}").to_lowercase(),
            Type::Projection { .. } => "associated type".to_string(),
            Type::Function { .. } => "fn".to_string(),
            Type::TraitObject(_) => "dyn Trait".to_string(),
            Type::Host(host) => match &**host {
                HostType::Web(WebType::Interface(name)) => name.clone(),
                HostType::Web(WebType::Value) => "value".to_string(),
                HostType::Web(WebType::Function) => "function".to_string(),
                HostType::Web(WebType::Runtime { class, .. }) => match class {
                    WebClass::Promise => "promise",
                    WebClass::Worker => "worker",
                    WebClass::WorkerScope => "worker_scope",
                }
                .to_string(),
                HostType::Swift(_) => "Apple's type".to_string(),
            },
        }
    }

    fn applied_drop_type_name(&self, name: String, arguments: &[Type]) -> String {
        if arguments.is_empty() {
            return name;
        }
        format!(
            "{name}<{}>",
            arguments
                .iter()
                .map(|argument| self.drop_type_name(argument))
                .collect::<Vec<_>>()
                .join(", ")
        )
    }
}
