//! A `#[track_caller]` function used as a value: through a function pointer Rust's shim reports
//! its definition; any other call of the value hands it the line of the `Fn` trait's method it
//! goes through (`CallerLocation::Handed`). A function's value holds nothing, so each use of a
//! local holding one is the function again, made for that use, and reified there if it is.

use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{TraitRef as RustTraitRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::expression::ExpressionKind;

use super::super::body::{BodyResolver, FnTrait};
use super::super::paths::std_key;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The trait of the `Fn` family `trait_id` is, where it is one.
    pub(in crate::resolve) fn fn_trait(&self, trait_id: DefId) -> Option<FnTrait> {
        let lang = self.resolver.tcx.lang_items();
        if lang.fn_trait() == Some(trait_id) {
            Some(FnTrait::Fn)
        } else if lang.fn_mut_trait() == Some(trait_id) {
            Some(FnTrait::FnMut)
        } else if lang.fn_once_trait() == Some(trait_id) {
            Some(FnTrait::FnOnce)
        } else {
            None
        }
    }

    /// Whether `ty` is a function that takes its caller's location, as a value of which a use
    /// reports where its context says.
    pub(in crate::resolve) fn tracked_function(&self, ty: Ty<'tcx>) -> bool {
        match ty.kind() {
            TyKind::FnDef(def_id, arguments) => {
                self.requires_caller(*def_id, arguments.skip_binder())
            }
            _ => false,
        }
    }

    /// Notes the function value `source` reifies to a function pointer, whose shim reports the
    /// function's definition.
    pub(in crate::resolve) fn note_reified(&mut self, source: ExprId) {
        let value = self.strip_scopes(source);
        self.reified.insert(value);
    }

    /// The function `ty` names, as a value made where `id` is: its context says where a
    /// `#[track_caller]` function reports a panic.
    pub(in crate::resolve) fn function_item(
        &mut self,
        id: ExprId,
        ty: Ty<'tcx>,
        span: Span,
    ) -> ExpressionKind {
        match ty.kind() {
            TyKind::FnDef(def_id, arguments) if self.resolver.is_user(*def_id) => {
                match self.resolver.symbol_of(*def_id) {
                    // A method of a trait is the method of the impl its arguments select.
                    Some(symbol)
                        if let Some(trait_def) = self.resolver.tcx.trait_of_assoc(*def_id) =>
                    {
                        let arguments = arguments.skip_binder();
                        ExpressionKind::TraitFunction {
                            method: symbol,
                            proof: Box::new(self.selected_proof(
                                RustTraitRef::from_assoc(self.resolver.tcx, trait_def, arguments),
                                span,
                            )),
                            own: self.method_arguments(*def_id, arguments, span),
                            caller: self.value_caller(id, *def_id, arguments),
                        }
                    }
                    // A generic function carries the arguments that choose what it is
                    // handed: its dictionaries and the drop glue of its type arguments.
                    Some(symbol)
                        if arguments
                            .skip_binder()
                            .non_erasable_generics()
                            .next()
                            .is_some() =>
                    {
                        let arguments = arguments.skip_binder();
                        ExpressionKind::Function(
                            self.reified_function_call(id, symbol, *def_id, arguments, span),
                        )
                    }
                    Some(symbol) if self.requires_caller(*def_id, arguments.skip_binder()) => {
                        ExpressionKind::Function(self.reified_function_call(
                            id,
                            symbol,
                            *def_id,
                            arguments.skip_binder(),
                            span,
                        ))
                    }
                    Some(symbol) => ExpressionKind::Item(symbol),
                    None => {
                        let signature = self
                            .resolver
                            .tcx
                            .fn_sig(*def_id)
                            .instantiate_identity()
                            .skip_binder();
                        let TyKind::Adt(adt, _) = signature.output().kind() else {
                            return self.unresolved(id, "a local function value").kind;
                        };
                        let Some(symbol) = self.resolver.symbol_of(adt.did()) else {
                            return self.unresolved(id, "a local constructor value").kind;
                        };
                        ExpressionKind::Constructor {
                            symbol,
                            variant: adt.variant_index_with_ctor_id(*def_id).as_usize(),
                            destructor: self.destructor_proofs(
                                adt.did(),
                                arguments.skip_binder(),
                                span,
                            ),
                        }
                    }
                }
            }
            // A constructor of the standard library's builds its value; any other function
            // is a closure that calls it.
            TyKind::FnDef(def_id, arguments) if !self.resolver.is_user(*def_id) => {
                let path = std_key(self.resolver.tcx, *def_id);
                match self.constructor_function(&path, ty, span) {
                    Some(constructor) => constructor,
                    None => self.function_value(id, *def_id, arguments.skip_binder()),
                }
            }
            _ => self.unresolved(id, "this zero-sized value").kind,
        }
    }
}
