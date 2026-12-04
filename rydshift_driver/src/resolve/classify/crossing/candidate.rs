//! What an item would be as an island: how each of its values crosses, where its export is
//! written, and the structs, enums and handles it is made of.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::Ty;
use rydshift_ir::island::classification::Candidate;
use rydshift_ir::island::classification::crossing::Crossing;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::home::DirectParam;

use super::super::home::home;
use super::{Crosser, Walked, direct_param, is_generic, normalized, scalar};

impl<'tcx> Crosser<'_, 'tcx> {
    /// What `def` is when it is reached through an export, or why it cannot be.
    pub(in crate::resolve::classify) fn candidate(
        &mut self,
        def: LocalDefId,
    ) -> Result<Candidate, CannotCross> {
        let tcx = self.tcx();
        match tcx.def_kind(def) {
            DefKind::Fn => {}
            // A method of an impl is a function of its own. One a trait provides is every
            // implementing type's, and is none of them until it is called.
            DefKind::AssocFn
                if matches!(tcx.def_kind(tcx.local_parent(def)), DefKind::Impl { .. }) => {}
            DefKind::AssocFn => return Err(CannotCross::ProvidedMethod),
            _ => return Err(CannotCross::NotAFunction),
        }
        if is_generic(tcx, def) {
            return Err(CannotCross::Generic);
        }
        if tcx.asyncness(def).is_async() {
            return Err(CannotCross::Async);
        }
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def).instantiate_identity().skip_normalization(),
        );
        let inputs: Vec<Ty<'tcx>> = signature
            .inputs()
            .iter()
            .map(|input| normalized(tcx, def, *input))
            .collect();
        let output = normalized(tcx, def, signature.output());
        let idents = tcx.fn_arg_idents(def);
        // A parameter that is taken apart, or not named at all, has no name of its own.
        let names: Vec<String> = (0..signature.inputs().len())
            .map(|index| {
                idents.get(index).copied().flatten().map_or_else(
                    || format!("argument{index}"),
                    |ident| ident.name.to_string(),
                )
            })
            .collect();
        let mut walked = Walked::default();
        let mut lends = Vec::new();
        for (input, name) in inputs.iter().zip(&names) {
            let lend =
                self.lend(*input, &mut walked)
                    .map_err(|refused| CannotCross::Parameter {
                        name: name.clone(),
                        ty: refused.within(*input),
                    })?;
            lends.push(lend);
        }
        let given = self
            .given(output, &mut walked)
            .map_err(|refused| CannotCross::Output {
                ty: refused.within(output),
            })?;
        self.borrows_lent(def, &lends)
            .map_err(|refused| CannotCross::Output {
                ty: refused.within(output),
            })?;
        let direct: Option<Vec<DirectParam>> = inputs
            .iter()
            .map(|input| direct_param(*input, self.memory))
            .collect();
        let direct_output = if output.is_unit() {
            Some(None)
        } else {
            scalar(output).map(Some)
        };
        // A function with any value that crosses as bytes crosses entirely as bytes, its slices
        // too: the export reads its arguments from one buffer.
        let crossing = match (direct, direct_output) {
            (Some(params), Some(output)) => Crossing::Direct { params, output },
            _ => Crossing::Bytes {
                params: lends,
                output: given,
            },
        };
        Ok(Candidate {
            names,
            crossing,
            home: home(tcx, def, self.shared)?,
            pointer_sized: walked.pointer_sized,
            records: walked.records,
            handles: walked.handles,
        })
    }
}
