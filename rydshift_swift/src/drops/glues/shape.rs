//! The type a module's enum of drop glue is written of: what only the code that names the enum can name
//! is a parameter of the enum's.

use std::cell::RefCell;

use rydshift_ir::generics::{GenericParamId, ParamOwner, Placeholder};
use rydshift_ir::host::HostType;
use rydshift_ir::host::swift::SwiftHostType;
use rydshift_ir::types::Type;

/// `ty` as the module's enum that drops it is written of: each projection, and each type only the
/// platform knows, a parameter of its own, which only the code that names the enum can name; those,
/// in that order; and each
/// parameter, of either kind, once, in the order the type names them.
pub(crate) fn glue_shape(ty: &Type) -> (Type, Vec<Type>, Vec<GenericParamId>) {
    let projected = RefCell::new(Vec::new());
    let shape = ty.replaced(&|part| {
        // Two values of types only the platform knows may be of two types.
        let opaque = match part {
            Type::Projection { .. } => false,
            Type::Host(host)
                if matches!(host.as_ref(), HostType::Swift(SwiftHostType::Opaque { .. })) =>
            {
                true
            }
            Type::Host(_)
            | Type::Parameter(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_) => return None,
        };
        let mut projections = projected.borrow_mut();
        let position = projections
            .iter()
            .position(|known| !opaque && known == part)
            .unwrap_or_else(|| {
                projections.push(part.clone());
                projections.len().saturating_sub(1)
            });
        Some(Type::Parameter(projected_parameter(position)))
    });
    let mut named = Vec::new();
    shape.collect_parameters(&mut named);
    let mut parameters = Vec::new();
    for param in named {
        if !parameters.contains(&param) {
            parameters.push(param);
        }
    }
    (shape, projected.into_inner(), parameters)
}

/// The type parameter a module's enum of drop glue is generic at for the projection at `index`
/// among those the type it drops holds: past every parameter an item declares, told apart by name.
pub(crate) fn projected_parameter(index: usize) -> GenericParamId {
    GenericParamId {
        index: u32::MAX,
        name: format!("Projected{index}"),
        is_self: false,
        owner: ParamOwner::Placeholder(Placeholder::GlueProjection),
    }
}
