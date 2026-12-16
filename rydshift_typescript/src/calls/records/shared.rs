//! The record of a closed proof, made once where a body makes it. A bound met again inside the
//! proofs of other bounds is the same proof, so its record is the constant that first made it;
//! written out each time, the records would grow with the power of how deep the proofs nest.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{EqCapability, Proof, ProofSource, Recurrence, TrustedCapability};
use rydshift_ir::layout::{ArgumentLayout, LayoutSite};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    /// Whether the record of `proof` is the same wherever the module makes it: it reads no
    /// dictionary, layout or codec of the code it is made in, names no type parameter of it, and
    /// refers back to no proof it is made inside of, nor does any proof it holds. The bound before
    /// a callee's arguments are substituted names the callee's parameters, not the code's.
    pub(super) fn closed_proof(&self, proof: &Proof) -> bool {
        if let Some((_, closed)) = self.closed_proofs.borrow().get(&proof.place()) {
            return *closed;
        }
        let own = match proof.source {
            ProofSource::Local(_)
            | ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::Platform
            | ProofSource::TypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::OpaqueZip => true,
            ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::HandedTypeName(_)
            | ProofSource::HandedTypeIdentity(_) => false,
        } && proof.recurrence == Recurrence::Own
            && self.closed_site(proof.layouts)
            && proof.members.is_empty()
            && proof.objects.is_empty()
            && proof.object_copy.is_none()
            && proof.eq != EqCapability::Handed
            && proof.trusted != TrustedCapability::Handed
            && !proof.trait_ref.mentions_parameters()
            && proof.type_arguments.iter().all(names_no_parameter)
            && proof
                .const_arguments
                .iter()
                .all(|argument| !argument.mentions_parameters());
        let closed = own
            && proof
                .nested
                .iter()
                .chain(&proof.supertraits)
                .chain(proof.asserted.as_deref())
                .all(|held| self.closed_proof(held));
        self.closed_proofs
            .borrow_mut()
            .insert(proof.place(), (proof.clone(), closed));
        closed
    }

    /// Whether what `site` hands a record is the same wherever it is handed: layouts known where
    /// it is written, and no codec, which is made of the proofs of the code it is in.
    fn closed_site(&self, site: Option<LayoutSite>) -> bool {
        let Some(site) = site else {
            return true;
        };
        let Some(layouts) = self.krate.layouts_of(site.krate) else {
            return false;
        };
        layouts.codec_site(site.index).is_empty()
            && layouts.site(site.index).is_some_and(|handed| {
                handed.iter().all(|layout| match layout {
                    ArgumentLayout::Known(_) | ArgumentLayout::Unknown | ArgumentLayout::Unread => {
                        true
                    }
                    ArgumentLayout::Need(_)
                    | ArgumentLayout::Requirement(_)
                    | ArgumentLayout::Framed { .. }
                    | ArgumentLayout::Composed(_)
                    | ArgumentLayout::Tabled(_) => false,
                })
            })
    }

    /// The constant that holds the record of `proof` where the code being written can read it,
    /// if a statement list it is written in declares one.
    pub(super) fn shared_record(&self, proof: &Proof) -> Option<JsExpression<'a>> {
        let name = self
            .shared_records
            .borrow()
            .iter()
            .rev()
            .find_map(|frame| frame.get(&proof.place()).map(|(_, name)| name.clone()))?;
        Some(self.js.ident(&name))
    }

    /// `record`, the record of `proof`, a closed proof, as a constant declared before the
    /// statement being written, where the code that follows reads it. Only the record of an impl
    /// of the program's is: its factory is called with its type arguments written out, where one
    /// of the standard library's takes them from the parameter it is handed to. A record that is
    /// a name already, one of a proof that holds none, which is as small as a name of it, one of
    /// a proof the program holds in one place, and one made where no statement list is open are
    /// written in place.
    pub(super) fn share_record(&self, proof: &Proof, record: JsExpression<'a>) -> JsExpression<'a> {
        let holds_none =
            proof.nested.is_empty() && proof.supertraits.is_empty() && proof.asserted.is_none();
        // The program's place and the copy `closed_proofs` keeps.
        let held_once = proof.holders() <= 2;
        if holds_none
            || held_once
            || !matches!(proof.source, ProofSource::Local(_))
            || matches!(
                record,
                JsExpression::Identifier(_) | JsExpression::StaticMemberExpression(_)
            )
            || self.shared_records.borrow().is_empty()
        {
            return record;
        }
        let name = self.temp("record");
        self.push(self.js.let_decl(&name, None, Some(record), true));
        if let Some(frame) = self.shared_records.borrow_mut().last_mut() {
            frame.insert(proof.place(), (proof.clone(), name.clone()));
        }
        self.js.ident(&name)
    }
}

fn names_no_parameter(ty: &Type) -> bool {
    !ty.mentions_parameters()
}
