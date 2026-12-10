//! The values the platform releases: a handle, a structure or a value of an opaque type of the
//! platform's may be the last to hold a value of Rust's, whose destructor Swift runs as it lets go
//! of it. One a local nothing names holds is let go of where Rust drops the local.

use rydshift_ir::adt::Representation;
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::swift::{Expression, Statement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// Whether a value of `ty` is one of the platform's, or holds one.
    pub(crate) fn releases(&self, ty: &Type) -> bool {
        self.releases_within(ty, &mut Vec::new())
    }

    fn releases_within(&self, ty: &Type, visiting: &mut Vec<Type>) -> bool {
        let mut any = |parts: &[Type]| {
            parts
                .iter()
                .any(|part| self.releases_within(part, visiting))
        };
        match ty {
            Type::Host(host) => match host.as_ref() {
                HostType::Swift(
                    SwiftHostType::Class { .. }
                    | SwiftHostType::Existential { .. }
                    | SwiftHostType::Structure { .. }
                    | SwiftHostType::Opaque { .. }
                    | SwiftHostType::Error,
                ) => true,
                HostType::Swift(
                    SwiftHostType::Platform
                    | SwiftHostType::MainThread
                    | SwiftHostType::Available(_)
                    | SwiftHostType::Pending { .. },
                )
                | HostType::Web(_) => false,
            },
            Type::Tuple(parts) | Type::Std(_, parts) => any(parts),
            Type::Array { element, .. } => any(std::slice::from_ref(element)),
            Type::Adt(symbol, arguments, _) => {
                if any(arguments) {
                    return true;
                }
                if visiting.contains(ty) {
                    return false;
                }
                visiting.push(ty.clone());
                let held =
                    self.context
                        .index
                        .adt(*symbol)
                        .is_some_and(|adt| match &adt.representation {
                            Representation::Fields(fields) => fields
                                .variants
                                .iter()
                                .flat_map(|variant| &variant.fields)
                                .any(|field| self.releases_within(&field.ty, visiting)),
                            Representation::Opaque(_) => false,
                        });
                visiting.pop();
                held
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_) => false,
        }
    }
}

/// What keeps the value `name` holds until here.
pub(crate) fn kept_until_here(name: &str) -> Statement {
    Statement::Expression(
        Expression::TypeName(SwiftType::named("Swift", &["withExtendedLifetime"])).call(vec![
            Expression::name(name),
            Expression::Closure {
                params: Vec::new(),
                throws: None,
                output: SwiftType::unit(),
                body: Vec::new(),
            }
            .contextual(),
        ]),
    )
}
