//! The type parameters of a method of a trait of the crate's own, whose values its protocol's
//! requirement is handed the glue type of, after the witnesses of its own bounds: a
//! requirement is generic at its own parameters, as a function of a module is, so each impl's
//! method and the default are handed them alike, and every call hands them.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParam, Generics};
use rydshift_ir::item::{Function, Impl, Trait, TraitMethod};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::callables::owning_params;
use super::type_params;
use crate::SwiftCodegen;
use crate::swift::Expression;

/// The own type parameters of a method, which Swift declares.
fn own_type_params(own: &Generics) -> impl Iterator<Item = &GenericParam> {
    type_params(own).filter(|param| !param.id.is_self)
}

impl<'ir> SwiftCodegen<'ir> {
    /// The trait of the crate's `implementation` is an impl of, and the method of it `function`
    /// meets, where the trait has a protocol of its own.
    pub(crate) fn declared_method(
        &self,
        implementation: &Impl,
        function: &Function,
    ) -> Option<(&'ir Trait, &'ir TraitMethod)> {
        let TraitId::User(symbol) = implementation.trait_ref.as_ref()?.trait_id else {
            return None;
        };
        let trait_item = self
            .context
            .index
            .trait_item(symbol)
            .filter(|trait_item| trait_item.host.is_none())?;
        let name = self.symbol_name(function.symbol)?;
        let method = trait_item
            .methods
            .iter()
            .find(|method| self.symbol_name(method.symbol).as_deref() == Some(name.as_str()))?;
        Some((trait_item, method))
    }

    /// The own type parameters of `own`, the generics of a method of `trait_item`, its
    /// requirement is handed the glue type of.
    pub(crate) fn method_dropped<'param>(
        &self,
        trait_item: &Trait,
        own: &'param Generics,
    ) -> Vec<&'param GenericParam> {
        if trait_item.host.is_some() {
            return Vec::new();
        }
        self.dropped_params(
            own_type_params(own),
            trait_item.generics.bounds.iter().chain(&own.bounds),
        )
    }

    /// The type parameters of `function`, a method of `implementation`, its witness is handed a
    /// glue type of: those in the places of the ones the requirement it meets is handed one for.
    pub(crate) fn impl_method_dropped<'param>(
        &self,
        implementation: &Impl,
        function: &'param Function,
    ) -> Vec<&'param GenericParam> {
        let Some((trait_item, method)) = self.declared_method(implementation, function) else {
            return Vec::new();
        };
        let dropped = self.method_dropped(trait_item, &method.generics);
        own_type_params(&method.generics)
            .zip(own_type_params(&function.generics))
            .filter(|(declared, _)| dropped.iter().any(|held| held.id == declared.id))
            .map(|(_, written)| written)
            .collect()
    }

    /// The glue types a call of a method of `trait_item`, whose own generics are `own`, hands
    /// at `arguments`, its own type arguments. A trait that stands for a protocol of Swift's is
    /// handed none, nor a type with glue.
    pub(crate) fn method_drop_glues(
        &self,
        trait_item: &Trait,
        own: &Generics,
        arguments: &[Type],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        if trait_item.host.is_some() {
            self.refuse_glue_but_owning(
                own_type_params(own),
                &owning_params(own),
                arguments,
                span,
            )?;
            return Some(Vec::new());
        }
        self.drop_glue_arguments(
            own_type_params(own),
            trait_item.generics.bounds.iter().chain(&own.bounds),
            &owning_params(own),
            arguments,
            span,
        )
    }

    /// The same for a method of a trait of the standard library's, which bounds only its own
    /// parameters and its `Self`.
    pub(crate) fn standard_drop_glues(
        &self,
        own: &Generics,
        arguments: &[Type],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        self.drop_glue_arguments(
            own_type_params(own),
            own.bounds.iter(),
            &owning_params(own),
            arguments,
            span,
        )
    }
}
