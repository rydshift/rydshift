//! The objects a trait object is made of its supertraits of the standard library's by: an
//! error's, a formatting trait's, and a supertrait of a runtime object's trait.

use rydshift_ir::call::TraitId;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;

use super::layout::LAYOUT;
use super::shape::Formatted;
use super::standard_kinds::Standard;
use super::{ERROR_HELD, ErrorMethod};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::dyn_witness::DynWitness;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl Lowering<'_, '_> {
    /// The `dyn Error` of `object`, written, sourced, described and caused as the object is,
    /// retaining `glue` where an owning object is upcast and otherwise dropping nothing.
    pub(super) fn error_supertrait(
        &mut self,
        object: SwiftExpression,
        glue: Option<SwiftExpression>,
    ) -> SwiftExpression {
        let render = |lowering: &mut Self, method: &str| {
            let formatter = lowering.fresh("formatter");
            SwiftExpression::Closure {
                params: vec![(formatter.clone(), Runtime::Formatter.ty(Vec::new()))],
                throws: Some(panics()),
                output: Runtime::FmtResult.ty(Vec::new()),
                body: vec![Statement::Return(Some(
                    object
                        .clone()
                        .member(method)
                        .call(vec![SwiftExpression::Name(formatter)])
                        .tried(),
                ))],
            }
        };
        let display = render(self, "Display_fmt");
        let debug = render(self, "Debug_fmt");
        let given = |method: ErrorMethod| SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: method.output(),
            body: vec![Statement::Return(Some(
                object
                    .clone()
                    .member(method.requirement())
                    .call(Vec::new())
                    .tried(),
            ))],
        };
        let [source, description, cause] = ErrorMethod::ALL.map(given);
        let glue = glue.unwrap_or(SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: Vec::new(),
        });
        // The layout of what the object was made of, and what a downcast reads of it, which the
        // error's object keeps.
        let layout = object.clone().member(LAYOUT).call(Vec::new());
        let held = object.member(ERROR_HELD).call(Vec::new());
        Runtime::Dyn(DynWitness::Error).value().call(vec![
            display,
            debug,
            source,
            description,
            cause,
            glue,
            layout,
            held,
        ])
    }

    /// The formatting supertrait object of `object`, retaining `glue` where an owning object is
    /// upcast and otherwise dropping nothing.
    pub(super) fn formatted_supertrait(
        &mut self,
        object: SwiftExpression,
        formatted: Formatted,
        glue: Option<SwiftExpression>,
    ) -> SwiftExpression {
        let formatter = self.fresh("formatter");
        let (runtime, method) = match formatted {
            Formatted::Display => (Runtime::Dyn(DynWitness::Display), "Display_fmt"),
            Formatted::Debug => (Runtime::Dyn(DynWitness::Debug), "Debug_fmt"),
        };
        let render = SwiftExpression::Closure {
            params: vec![(formatter.clone(), Runtime::Formatter.ty(Vec::new()))],
            throws: Some(panics()),
            output: Runtime::FmtResult.ty(Vec::new()),
            body: vec![Statement::Return(Some(
                object
                    .clone()
                    .member(method)
                    .call(vec![SwiftExpression::Name(formatter)])
                    .tried(),
            ))],
        };
        let glue = glue.unwrap_or(SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: Vec::new(),
        });
        let layout = object.member(LAYOUT).call(Vec::new());
        runtime.value().call(vec![render, glue, layout])
    }

    /// `object`, the runtime's object of `standard`, made the object of the supertrait each of
    /// `steps` reaches in turn, by each runtime type's own upcast, which keeps the glue.
    pub(super) fn standard_upcasts(
        &mut self,
        object: SwiftExpression,
        standard: Standard,
        steps: &[SupertraitStep],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut reached = object;
        let mut current = standard;
        for step in steps.iter().map(|step| step.trait_id) {
            let upcast = if current == Standard::BufRead && step == TraitId::Std(StdTrait::IoRead) {
                Some(("upcastRead", Standard::IoRead))
            } else if current == Standard::DerefMut && step == TraitId::Std(StdTrait::Deref) {
                Some(("upcastDeref", Standard::Deref))
            } else if current == Standard::PartialOrd && step == TraitId::Std(StdTrait::PartialEq) {
                Some(("upcastPartialEq", Standard::PartialEq))
            } else if current == Standard::IndexMut && step == TraitId::Std(StdTrait::Index) {
                Some(("upcastIndex", Standard::Index))
            } else if current == Standard::View(ViewTrait::BorrowMut)
                && step == TraitId::Std(StdTrait::View(ViewTrait::Borrow))
            {
                Some(("upcastBorrow", Standard::View(ViewTrait::Borrow)))
            } else {
                None
            };
            let Some((member, upcast)) = upcast else {
                self.module.error(
                    span,
                    "rydshift: an upcast of a trait object of the standard library's to what its trait does not stand on",
                );
                return None;
            };
            reached = reached.member(member).call(Vec::new());
            current = upcast;
        }
        Some(reached)
    }
}
