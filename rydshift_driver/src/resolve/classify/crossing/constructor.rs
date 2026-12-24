//! A constructor of a type whose values stay in the island: what builds a value of fields that
//! cross, for code that cannot run in the island itself.

use rustc_abi::{FieldIdx, VariantIdx};
use rustc_hir::def::DefKind;
use rustc_middle::ty::{AdtDef, GenericArgs, Ty, TypingEnv};
use rydshift_ir::island::classification::Candidate;
use rydshift_ir::island::classification::crossing::{Access, Crossing, Lend, LentValues};
use rydshift_ir::island::classification::homes::{Home, Located, Relay, Safety};
use rydshift_ir::island::home::ReadOrder;

use super::super::home::place::place;
use super::normalized::normalized;
use super::{Crosser, Walked, is_generic};

impl<'tcx> Crosser<'_, 'tcx> {
    /// The constructor of the variant `variant` of `adt`, which takes its fields in `order`, the
    /// order they are written in, as an island function: when it can be one, a struct or an
    /// enum of the crate in a module, whose fields cross whole into the value it gives. A field
    /// that borrows would borrow past the call that lent it.
    pub(in super::super) fn constructor(
        &mut self,
        adt: AdtDef<'tcx>,
        variant: VariantIdx,
        order: &[FieldIdx],
    ) -> Option<Candidate> {
        let tcx = self.tcx();
        let local = adt.did().as_local()?;
        let module = tcx.local_parent(local);
        if is_generic(tcx, local) || tcx.def_kind(module) != DefKind::Mod {
            return None;
        }
        let declared = adt.variant(variant);
        let arguments = GenericArgs::identity_for_item(tcx, adt.did());
        let env = TypingEnv::post_analysis(tcx, local);
        let mut walked = Walked::default();
        let mut names = Vec::new();
        let mut lends = Vec::new();
        let mut written = Vec::new();
        for (index, field) in order.iter().enumerate() {
            let field = declared.fields.get(*field)?;
            let ty: Ty<'tcx> = normalized(tcx, env, field.ty(tcx, arguments).skip_normalization());
            let lend = self.lend(ty, &mut walked).ok()?;
            if !matches!(
                lend,
                Lend::Owned | Lend::Taken(_) | Lend::Handle(Access::Moved | Access::Copied)
            ) {
                return None;
            }
            let name = format!("field{index}");
            written.push(format!("{}: {name}", field.ident(tcx)));
            names.push(name);
            lends.push(lend);
        }
        let output = tcx
            .type_of(adt.did())
            .instantiate_identity()
            .skip_normalization();
        let given = self.given(output, &mut walked).ok()?;
        let path = match adt.is_enum() {
            true => format!("super::{}::{}", tcx.item_ident(local), declared.name),
            false => format!("super::{}", tcx.item_ident(local)),
        };
        Some(Candidate {
            proxies: Default::default(),
            aliases: Default::default(),
            home: Home {
                place: place(tcx, module, self.shared).ok()?,
                relay: Relay::default(),
                function: format!(
                    "(|{}| {path} {{ {} }})",
                    names.join(", "),
                    written.join(", ")
                ),
                safety: Safety::Safe,
                located: Located::Own,
            },
            names,
            crossing: Crossing::Bytes {
                params: lends,
                output: given,
            },
            // A struct's fields borrow nothing, so none is in another.
            order: ReadOrder::default(),
            // A constructor is lent nothing, so what it gives refers to nothing it was lent.
            lent_values: LentValues::Copied,
            lent_layouts: Vec::new(),
            pointer_sized: walked.pointer_sized,
            records: walked.records,
            handles: walked.handles,
        })
    }
}
