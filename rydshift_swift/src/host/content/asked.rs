//! What generic code asks of a type that conforms to a protocol of Swift's itself where no witness
//! gives it: a requirement that gives what conforms to such a protocol too, whose type only the
//! platform names, is asked of what conforms for the value.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::host::swift::Operand;
use rydshift_ir::host::swift::conformance::{
    RequirementAccess, SwiftConformance, SwiftRequirement,
};
use rydshift_ir::item::TraitMethod;
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::CONTENT;
use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::host::conversion::Handing;
use crate::host::requirement::witnesses_method;
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// What the requirement `method` of the protocol `trait_id` stands for gives of `arguments`, a
    /// conformer generic code is lent first.
    pub(crate) fn conformer_requirement(
        &mut self,
        (trait_id, conformance): (SymbolId, &SwiftConformance),
        method: SymbolId,
        arguments: Vec<(Expression, &Type)>,
        caller: Option<CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Expression> {
        let Some(requirement) = conformance
            .requirements
            .iter()
            .find(|requirement| requirement.method == method)
        else {
            self.module.error(
                span,
                "rydshift: a call of a requirement its protocol does not have",
            );
            return None;
        };
        // Nothing of Rust's location reaches a requirement but through what it is handed.
        self.caller_consumed = true;
        let location = match caller {
            Some(caller) => Some(self.caller_location(caller, span)?),
            None => None,
        };
        let handing = location.as_ref().map_or(Handing::Entry, Handing::Call);
        let mut conformer = None;
        let mut handed = Vec::new();
        for (operand, (value, ty)) in requirement.operands.iter().zip(arguments) {
            match operand {
                Operand::Conformer => {
                    conformer = Some(self.content_value(trait_id, value, ty, span)?);
                }
                Operand::Token => out.push(Statement::Assign {
                    target: Expression::name("_"),
                    value,
                }),
                Operand::Argument { label, conversion } => handed.push(Argument {
                    label: label.clone(),
                    value: self.platform_value(conversion, value, ty, handing, span)?,
                }),
                Operand::Receiver(_) => return self.no_receiver(span),
            }
        }
        self.required_of(requirement, conformer, handed, span)
    }

    /// What `requirement` gives of `conformer`, handed `handed`.
    pub(super) fn required_of(
        &self,
        requirement: &SwiftRequirement,
        conformer: Option<Expression>,
        handed: Vec<Argument>,
        span: SpanId,
    ) -> Option<Expression> {
        match (requirement.access, conformer) {
            (RequirementAccess::Property, Some(conformer)) => {
                Some(conformer.member(&requirement.name))
            }
            (RequirementAccess::Method, Some(conformer)) => {
                Some(conformer.member(&requirement.name).call_with(handed))
            }
            (RequirementAccess::Initializer, None) => {
                Some(Expression::TypeName(SwiftType::named(CONTENT, &[])).call_with(handed))
            }
            (RequirementAccess::Property | RequirementAccess::Method, None)
            | (RequirementAccess::Initializer, Some(_)) => self.no_receiver(span),
        }
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The trait `proof` is of and the protocol it stands for, where `method` of it is asked of
    /// what conforms: no witness gives it, nor does the impl the proof selects write it.
    pub(crate) fn asked_of_content(
        &self,
        proof: &Proof,
        method: &TraitMethod,
    ) -> Option<(SymbolId, &'ir SwiftConformance)> {
        let TraitId::User(trait_id) = proof.trait_ref.trait_id else {
            return None;
        };
        let conformance = self.direct_conformance_of(trait_id)?;
        let written = if let ProofSource::Local(implementation) = &proof.source
            && let Some(implementation) = self.context.index.implementation(*implementation)
        {
            let name = self.symbol_name(method.symbol);
            implementation
                .functions
                .iter()
                .any(|function| self.symbol_name(function.symbol) == name)
        } else {
            false
        };
        let witnessed = witnesses_method(self.context.index.trait_item(trait_id)?, method);
        (!witnessed && !written).then_some((trait_id, conformance))
    }
}
