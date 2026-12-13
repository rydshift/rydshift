//! The witness of a bound of a crossed object's method on the impl's own type, a standard iterator
//! the impl holds otherwise than the caller, at the impl's form of it: written at that form as at
//! any iterator where the bound's impl is the standard library's of every iterator or of every
//! type, and otherwise the caller's impl reached through the crossing the code handing the view
//! registered of the two forms, and of what an `AsRef<[T]>` gives, the elements: the runtime's
//! converted witnesses of the standard library's traits (`iter/ConvertedWitnesses.swift`) and the
//! module's converted forwarder of one of the crate's (`items/traits/forwarder/converted.rs`).

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;

use crate::SwiftCodegen;
use crate::items::traits::forwarder::converted::{FormMember, converted_runtime};
use crate::runtime::{LendingName, Runtime, Viewed};
use crate::swift::Type as SwiftType;

/// What a forwarder of the view of an iterator is never asked for at the impl's form: the witness
/// of a trait no standard iterator meets, or of a marker, which has none.
const UNMET: &str = "rydshift: the witness at the impl's form of a standard iterator of a trait no standard iterator has one of";

/// The impl's form of a standard iterator the caller holds otherwise: the iterator, and what it
/// yields, as the impl holds them, and the iterator as the caller holds it.
pub(crate) struct ImplForm {
    pub(crate) form: SwiftType,
    pub(crate) item: Option<SwiftType>,
    pub(crate) caller: SwiftType,
}

impl SwiftCodegen<'_> {
    /// The witness at `form` of `on`, a bound of a crossed object's method on the impl's own type,
    /// of which `caller` is the caller's impl at the caller's form; `element` is the impl's form
    /// of the elements an `AsRef<[T]>` gives, and `members` the impl's form of each parameter of
    /// a trait of the crate's the impl holds otherwise than the caller, with the caller's.
    pub(crate) fn form_witness(
        &self,
        form: &ImplForm,
        (on, caller): (&TraitRef, &SwiftType),
        element: Option<&SwiftType>,
        members: &[FormMember],
        span: SpanId,
    ) -> Option<SwiftType> {
        let held = || form.form.clone();
        let TraitId::Std(standard) = on.trait_id else {
            let TraitId::User(symbol) = on.trait_id else {
                self.error(span, UNMET);
                return None;
            };
            let Some(item) = form.item.clone() else {
                self.error(span, UNMET);
                return None;
            };
            return self.converted_forwarder(
                symbol,
                caller.clone(),
                (held(), item, form.caller.clone()),
                members,
                span,
            );
        };
        if let Some(converted) = converted_runtime(on.trait_id) {
            return Some(Runtime::Viewed(converted).ty(vec![caller.clone(), held()]));
        }
        let reflexive = on.types().next() == Some(&on.self_ty);
        let item = || {
            let item = form.item.clone();
            if item.is_none() {
                self.error(span, UNMET);
            }
            item
        };
        let stepping = || Some(Runtime::IteratingAs.ty(vec![item()?, held()]));
        let from = || Runtime::Reflexive.ty(vec![held()]);
        let into = || Runtime::IntoByFrom.ty(vec![from()]);
        let try_from = || Runtime::TryFromByInto.ty(vec![into()]);
        let witness = if standard == StdTrait::Iterator {
            stepping()?
        } else if standard == StdTrait::DoubleEndedIterator {
            Runtime::BackIteratingAs.ty(vec![item()?, held()])
        } else if standard == StdTrait::ExactSizeIterator {
            Runtime::ExactIteratingAs.ty(vec![item()?, held()])
        } else if standard == StdTrait::IntoIterator {
            Runtime::Iterable.ty(vec![stepping()?])
        } else if standard == StdTrait::From && reflexive {
            from()
        } else if standard == StdTrait::Into && reflexive {
            into()
        } else if standard == StdTrait::TryFrom && reflexive {
            try_from()
        } else if standard == StdTrait::TryInto && reflexive {
            Runtime::TryIntoByTryFrom.ty(vec![try_from()])
        } else if standard == StdTrait::View(ViewTrait::Borrow) && reflexive {
            Runtime::Itself.ty(vec![held()])
        } else if standard == StdTrait::View(ViewTrait::BorrowMut) && reflexive {
            Runtime::Lending(LendingName::Iter).ty(vec![held(), item()?])
        } else if standard == StdTrait::ToOwned {
            Runtime::Viewed(Viewed::ConvertedToOwned).ty(vec![caller.clone(), held()])
        } else if standard == StdTrait::Any {
            Runtime::Viewed(Viewed::ConvertedAny).ty(vec![caller.clone(), held()])
        } else if standard == StdTrait::View(ViewTrait::AsRef)
            && let Some(element) = element
        {
            Runtime::Viewed(Viewed::ConvertedAsRef).ty(vec![
                caller.clone(),
                held(),
                element.clone(),
            ])
        } else {
            self.error(span, UNMET);
            return None;
        };
        Some(witness)
    }
}
