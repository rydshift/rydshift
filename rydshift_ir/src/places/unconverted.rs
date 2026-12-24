//! Where a published translation, generated before the program that imports it, holds references as
//! values where the program keeps their places, and no conversion at a call reaches them: in the
//! fields of its types, in what its traits' methods take and give, and in what it calls a callable
//! with. A program generates such a crate from its source instead.

use crate::adt::Adt;
use crate::call::TraitId;
use crate::generics::Generics;
use crate::item::{Function, Item};
use crate::std_item::StdTrait;
use crate::types::Type;
use crate::{Crate, Module, Origin};

use super::Addressed;

/// Whether the crate of `modules`, published keeping `kept`, holds so a reference whose place the
/// program, which addresses `program`, keeps.
pub fn unconverted(modules: &[Module], kept: &Addressed, program: &Addressed) -> bool {
    let apart = Apart { kept, program };
    !program.is_empty()
        && modules
            .iter()
            .flat_map(|module| &module.items)
            .any(|item| apart.item(item))
}

/// Whether a published translation `krate` links holds so what the program that addresses `program`
/// keeps: the build generates it from its source, and `krate` again then, so what this generation
/// has no place for is no error of the program's.
pub fn awaits_source(krate: &Crate, program: &Addressed) -> Result<bool, String> {
    for linked in &krate.linked {
        if matches!(linked.origin, Origin::Published(_))
            && unconverted(linked.items.load()?, &linked.addressed, program)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

struct Apart<'set> {
    kept: &'set Addressed,
    program: &'set Addressed,
}

impl Apart<'_> {
    fn item(&self, item: &Item) -> bool {
        match item {
            Item::Function(function) => self.function(function),
            Item::Impl(implementation) => {
                self.bounds(&implementation.generics)
                    || implementation
                        .functions
                        .iter()
                        .any(|function| self.function(function))
            }
            Item::Trait(trait_item) => {
                trait_item.reachable
                    && trait_item.methods.iter().any(|method| {
                        method
                            .params
                            .iter()
                            .chain([&method.output])
                            .any(|ty| self.inside(ty) || self.called(ty))
                    })
            }
            Item::Adt(adt) => adt.reachable && self.fields(adt),
            Item::Constant(constant) => constant.reachable && self.inside(&constant.ty),
            Item::TypeAlias(_) => false,
        }
    }

    /// Whether the two hold a shared reference to `pointee` otherwise.
    fn differs(&self, pointee: &Type) -> bool {
        self.program.holds(pointee) && !self.kept.holds(pointee)
    }

    /// Whether they hold one inside `ty` otherwise, one `ty` itself is aside: how that passes is
    /// each function's own to say.
    fn inside(&self, ty: &Type) -> bool {
        let held = match ty {
            Type::Reference { pointee, .. } => pointee,
            _ => ty,
        };
        self.anywhere(held)
    }

    fn anywhere(&self, ty: &Type) -> bool {
        let mut referred = Vec::new();
        ty.shared_pointees(&mut referred);
        referred.iter().any(|pointee| self.differs(pointee))
    }

    /// Whether a field does, whose reference to a type parameter's value may be one to any type.
    fn fields(&self, adt: &Adt) -> bool {
        adt.fields()
            .into_iter()
            .flat_map(|fields| &fields.variants)
            .flat_map(|variant| &variant.fields)
            .any(|field| {
                let mut referred = Vec::new();
                field.ty.shared_pointees(&mut referred);
                referred.iter().any(|pointee| {
                    self.differs(pointee)
                        || matches!(pointee, Type::Parameter(_) | Type::Projection { .. })
                            && !self.kept.holds(pointee)
                }) || self.called(&field.ty)
            })
    }

    fn function(&self, function: &Function) -> bool {
        function.reachable
            && (self.bounds(&function.generics)
                || function
                    .parameter_types()
                    .iter()
                    .any(|taken| self.called(taken)))
    }

    /// Whether a callable `generics` takes is called with one.
    fn bounds(&self, generics: &Generics) -> bool {
        generics.bounds.iter().any(|bound| {
            matches!(
                bound.trait_id,
                TraitId::Std(StdTrait::Fn | StdTrait::FnMut | StdTrait::FnOnce)
            ) && bound.types().any(|arguments| self.anywhere(arguments))
        })
    }

    /// Whether a callable inside `ty` is called with one.
    fn called(&self, ty: &Type) -> bool {
        let found = std::cell::Cell::new(false);
        ty.replaced(&|part| {
            if let Type::Function { params, .. } = part
                && params.iter().any(|param| self.anywhere(param))
            {
                found.set(true);
            }
            None
        });
        found.get()
    }
}

#[cfg(test)]
mod tests {
    use super::{Addressed, Apart};
    use crate::call::TraitId;
    use crate::generics::{GenericArgument, Generics, TraitRef};
    use crate::item::{CallerKind, Code, Function, FunctionKind};
    use crate::std_item::{StdTrait, StdType};
    use crate::symbol::{CrateKey, SymbolId};
    use crate::types::{CallerTracking, Captures, Cloning, Ty, Type, Tys};

    fn addressing(types: Vec<Type>) -> Addressed {
        Addressed::default()
            .grown(types, Vec::new())
            .unwrap_or_default()
    }

    fn text() -> Type {
        Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Str),
        }
    }

    fn optional(held: Type) -> Type {
        Type::Std(StdType::Option, Tys::new(vec![held]))
    }

    fn callable(param: Type) -> Type {
        Type::Function {
            params: Tys::new(vec![param]),
            output: Ty::new(Type::Unit),
            captures: Captures::None,
            cloning: Cloning::Shares,
            caller: CallerTracking::Own,
        }
    }

    fn taking(output: Type, bounds: Vec<TraitRef>) -> Function {
        Function {
            symbol: SymbolId {
                krate: CrateKey(1),
                index: 1,
            },
            kind: FunctionKind::Function,
            caller: CallerKind::Own,
            requirement: None,
            lending: Vec::new(),
            generics: Generics {
                bounds,
                ..Generics::default()
            },
            output,
            code: Code::Declared {
                params: Vec::new(),
                erased: Vec::new(),
                held: None,
            },
            reachable: true,
            declared: None,
        }
    }

    #[test]
    fn only_a_reference_the_two_hold_otherwise_is_apart() {
        let (program, none) = (addressing(vec![Type::Str]), Addressed::default());
        let apart = Apart {
            kept: &none,
            program: &program,
        };
        assert!(apart.inside(&optional(text())));
        // How one passes on its own is its function's to say.
        assert!(!apart.inside(&text()));
        assert!(!apart.inside(&optional(Type::Bool)));
        let alike = Apart {
            kept: &program,
            program: &program,
        };
        assert!(!alike.inside(&optional(text())));
    }

    #[test]
    fn what_a_callable_is_called_with_is_apart_and_what_a_function_gives_is_not() {
        let (program, none) = (addressing(vec![Type::Str]), Addressed::default());
        let apart = Apart {
            kept: &none,
            program: &program,
        };
        assert!(apart.called(&optional(callable(text()))));
        assert!(!apart.called(&callable(Type::Bool)));
        assert!(!apart.function(&taking(optional(text()), Vec::new())));
        let bound = TraitRef {
            trait_id: TraitId::Std(StdTrait::Fn),
            self_ty: Type::Bool,
            arguments: vec![GenericArgument::Type(Type::Tuple(Tys::new(vec![text()])))],
        };
        assert!(apart.function(&taking(Type::Unit, vec![bound])));
    }
}
