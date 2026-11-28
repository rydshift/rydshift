//! A method a trait object's vtable leaves out, which the object's witness still meets.

use rydshift_ir::item::{RequirementCaller, Trait, TraitMethod};

use crate::SwiftCodegen;
use crate::items::shims::requirement_shim;
use crate::swift::{Declaration, Expression, Literal, Statement};

impl<'ir> SwiftCodegen<'ir> {
    /// A method excluded from a Rust trait object's vtable still has to meet the full Swift
    /// witness protocol, its shim too where only some impl tracks it. Rust permits the object
    /// only when the method requires `Self: Sized`, so these bodies cannot be reached by a
    /// well-typed Rust program.
    pub(super) fn omitted_object_method(
        &self,
        method: &'ir TraitMethod,
        trait_item: &'ir Trait,
    ) -> Option<Vec<Declaration>> {
        let requirement = self.requirement(method, trait_item)?;
        let shim = match method.caller {
            RequirementCaller::ImplTracked => requirement_shim(&requirement),
            RequirementCaller::Own | RequirementCaller::Tracked => None,
        };
        std::iter::once(requirement)
            .chain(shim)
            .map(|declared| {
                let Declaration::Function(mut function) = declared else {
                    return None;
                };
                function.body = Some(vec![Statement::Expression(
                    Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                        Literal::String(
                            "a Self: Sized method called through a trait object's witness"
                                .to_owned(),
                        ),
                    )]),
                )]);
                Some(Declaration::Function(function))
            })
            .collect()
    }
}
