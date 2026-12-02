//! A `proc_macro` stream's `Extend`, through its record or called directly: the runtime makes room
//! for the hint's lower bound, then takes each item, of which no stream holds anything.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::proc_macro::StreamExtension;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// The stream `target` extended by `items` as `taken` says it takes them.
    pub(crate) fn stream_extended(
        &self,
        taken: StreamExtension,
        target: JsExpression<'a>,
        items: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let name = match taken {
            StreamExtension::Trees => "extendTrees",
            StreamExtension::Streams => "extendStreams",
            StreamExtension::Items => "extendItems",
        };
        self.js.call(
            self.runtime_member(RuntimeValue::TokenStream, name),
            [target, items],
        )
    }
}

/// How the impl of `Extend` among `impls` that extends a stream takes its items, where one does.
pub(crate) fn stream_extension(impls: &[Proof]) -> Option<StreamExtension> {
    impls
        .iter()
        .filter(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::Extend))
        .find_map(|proof| {
            StreamExtension::of(
                proof.trait_ref.self_ty.peel_references(),
                proof.trait_ref.types().next()?,
            )
        })
}
