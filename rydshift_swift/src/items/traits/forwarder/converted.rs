//! The witness of a trait of the crate's for a form of a type the caller holds otherwise, met by
//! the caller's impl, which the module declares the first time it needs it: generic at the
//! caller's witness, `Impl`, and at the form, `Form`. Each requirement is the impl's, a value of
//! the form it takes crossed to the caller's form and one it gives crossed back, each as the code
//! that handed a view registered of the two (`iter/CrossedViews.swift`), inside the types
//! `nested.rs` crosses; each associated type is the impl's, and the witness of a bound on `Self`
//! the one at the form as a bound on the impl's own iterator is (`handed/iterated/converted.rs`),
//! of the form and what it yields, `FormItem`. A parameter of the trait the form holds otherwise
//! than the impl, as a closure the iterator yields, is generic at the form too, `Form_<name>`,
//! and crossed as the form is (`member.rs`); a forwarder is declared per trait and set of them.
//! Each crosses through what the caller holds it as, `Caller` and `Caller_<name>`, to and from
//! which the code handing the view registered each form, so no crossing depends on a caller the
//! registration does not name.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::IMPL;
use super::members::impl_member;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::handed::iterated::converted::ImplForm;
use crate::generics::own_bound;
use crate::paths;
use crate::runtime::{Runtime, Viewed};
use crate::swift::{Declaration, Generic, Type as SwiftType};
use crate::witnesses::associated::bound_member;
use member::{FormLeaves, converted_member};

mod member;

/// The generic parameters of a converted forwarder that are the form it meets the trait at, an
/// iterator, and what that form yields.
const FORM: &str = "Form";
const FORM_ITEM: &str = "FormItem";

/// A form of the trait's parameter `name` a converted forwarder is generic at, `held`, and what
/// the caller holds it as, `caller`.
pub(crate) struct FormMember {
    pub(crate) name: String,
    pub(crate) held: SwiftType,
    pub(crate) caller: SwiftType,
}

/// The generic of a converted forwarder that is what the caller holds `member`, `Value` or a
/// parameter of the trait, as.
fn caller_form(member: &str) -> String {
    if member == VALUE {
        "Caller".to_owned()
    } else {
        format!("Caller_{member}")
    }
}

/// The runtime's witness of `trait_id` at a form of a type the caller holds otherwise, by the
/// caller's impl through the crossing of the two forms, where it has one.
pub(crate) fn converted_runtime(trait_id: TraitId) -> Option<Viewed> {
    if trait_id == TraitId::Std(StdTrait::Clone) {
        Some(Viewed::ConvertedClone)
    } else if trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) {
        Some(Viewed::ConvertedDebug)
    } else if trait_id == TraitId::Std(StdTrait::Default) {
        Some(Viewed::ConvertedDefault)
    } else {
        None
    }
}

/// A converted forwarder the module declares: of the trait `symbol`, generic at the form of each
/// of its parameters `members`, and its declaration once made.
pub(crate) struct ConvertedForwarder {
    symbol: SymbolId,
    members: Vec<String>,
    declaration: Option<Declaration>,
}

/// The name of the module's converted forwarder it declared `index`th.
fn forwarder_name(index: usize) -> String {
    format!("ConvertedForwarded{index}")
}

/// The generic of a converted forwarder that is the form of the trait's parameter `member`.
fn member_form(member: &str) -> String {
    format!("{FORM}_{member}")
}

impl<'ir> SwiftCodegen<'ir> {
    /// The witness at `form` of the trait of the crate's `symbol`, met by `caller`, the caller's
    /// impl, where `item` is what the form yields and `held` what the caller holds the type as,
    /// and each of `members` a parameter of the trait held as its form: the module's converted
    /// forwarder of the trait and those parameters.
    pub(crate) fn converted_forwarder(
        &self,
        symbol: SymbolId,
        caller: SwiftType,
        (form, item, held): (SwiftType, SwiftType, SwiftType),
        members: &[FormMember],
        place: SpanId,
    ) -> Option<SwiftType> {
        let names: Vec<String> = members.iter().map(|member| member.name.clone()).collect();
        let index = self.converted_forwarder_index(symbol, names, place)?;
        let mut path = paths::namespace(self.module);
        path.push(forwarder_name(index));
        let mut arguments = vec![caller, form, item, held];
        arguments.extend(members.iter().map(|member| member.held.clone()));
        arguments.extend(members.iter().map(|member| member.caller.clone()));
        Some(SwiftType::Named { path, arguments })
    }

    /// The index of the module's converted forwarder of the trait `symbol`, declared the first
    /// time it is asked for.
    fn converted_forwarder_index(
        &self,
        symbol: SymbolId,
        members: Vec<String>,
        place: SpanId,
    ) -> Option<usize> {
        if let Some(known) = self
            .converted_forwarders
            .borrow()
            .iter()
            .position(|forwarder| forwarder.symbol == symbol && forwarder.members == members)
        {
            return Some(known);
        }
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(place, "rydshift: a trait the crate does not have");
            return None;
        };
        let Some(own) = own_bound(trait_item) else {
            self.error(place, "rydshift: a trait without its bound of `Self`");
            return None;
        };
        let protocol = self.witness_protocol(TraitId::User(symbol), place)?;
        let index = {
            let mut forwarders = self.converted_forwarders.borrow_mut();
            forwarders.push(ConvertedForwarder {
                symbol,
                members: members.clone(),
                declaration: None,
            });
            forwarders.len().saturating_sub(1)
        };
        let made = self.trait_scoped(trait_item, own, || {
            self.converted_forwarder_declaration(
                trait_item,
                (protocol, own),
                (index, &members),
                place,
            )
        })?;
        let mut forwarders = self.converted_forwarders.borrow_mut();
        let Some(entry) = forwarders.get_mut(index) else {
            self.error(
                place,
                "rydshift: a forwarder of views the module did not number",
            );
            return None;
        };
        entry.declaration = Some(made);
        Some(index)
    }

    /// The converted forwarder of `trait_item`, whose protocol is `protocol` and whose own bound
    /// is at `own`, declared `index`th, generic at the form of each of `members`.
    fn converted_forwarder_declaration(
        &self,
        trait_item: &'ir Trait,
        (protocol, own): (SwiftType, usize),
        (index, members): (usize, &[String]),
        place: SpanId,
    ) -> Option<Declaration> {
        let leaves = FormLeaves { crossed: members };
        let is_self = |ty: &Type| matches!(ty, Type::Parameter(param) if param.is_self);
        let form = SwiftType::named(FORM, &[]);
        let mut forwarded = Vec::new();
        for member in self.protocol_requirements(trait_item, own, place)? {
            match member {
                Declaration::AssociatedType {
                    name, requirements, ..
                } if name == VALUE => {
                    if !requirements.is_empty() {
                        return self.unsupported(
                            Some(place),
                            "a trait of the crate's whose protocol bounds its `Value`, as the bound of a trait object's method on a form of a type the caller holds otherwise",
                        );
                    }
                    forwarded.push(Declaration::TypeAlias {
                        name,
                        ty: form.clone(),
                    });
                }
                Declaration::AssociatedType { name, .. } => {
                    // The witness of a bound of the trait on `Self` is the bound's at the form;
                    // any other member is the impl's.
                    let on_self = trait_item
                        .generics
                        .bounds
                        .iter()
                        .enumerate()
                        .find(|(position, bound)| {
                            *position != own
                                && bound_member(*position) == name
                                && is_self(&bound.self_ty)
                        })
                        .map(|(_, bound)| bound);
                    let ty = match on_self {
                        Some(bound) => self.form_supertrait(bound, impl_member(&name), place)?,
                        None if members.contains(&name) => {
                            SwiftType::named(&member_form(&name), &[])
                        }
                        None => impl_member(&name),
                    };
                    forwarded.push(Declaration::TypeAlias { name, ty });
                }
                Declaration::Function(requirement) => match converted_member(&requirement, &leaves)
                {
                    Ok(function) => forwarded.push(Declaration::Function(function)),
                    Err(what) => return self.unsupported(Some(place), what),
                },
                Declaration::MainActor(_)
                | Declaration::Disfavored(_)
                | Declaration::Entry(_)
                | Declaration::Namespace { .. }
                | Declaration::Extension { .. }
                | Declaration::Conformance { .. }
                | Declaration::Struct { .. }
                | Declaration::GenericStruct { .. }
                | Declaration::Enum { .. }
                | Declaration::Stored { .. }
                | Declaration::Computed { .. }
                | Declaration::StaticComputed { .. }
                | Declaration::Initializer { .. }
                | Declaration::OverridingInitializer { .. }
                | Declaration::Override(_)
                | Declaration::Private(_)
                | Declaration::Static { .. }
                | Declaration::Protocol { .. }
                | Declaration::TypeAlias { .. }
                | Declaration::Class { .. }
                | Declaration::FinalClass { .. }
                | Declaration::Deinit(_)
                | Declaration::Witness { .. } => {
                    return self.unsupported(
                        Some(place),
                        "a trait of the crate's whose protocol requires other than types and functions, as the bound of a trait object's method on a form of a type the caller holds otherwise",
                    );
                }
            }
        }
        // The form is the runtime's iterator of its items where the trait is an iterator trait's,
        // whose witness at the form is the runtime's of that iterator.
        let iterated = trait_item.generics.bounds.iter().any(|bound| {
            is_self(&bound.self_ty)
                && matches!(
                    bound.trait_id,
                    TraitId::Std(
                        StdTrait::Iterator
                            | StdTrait::DoubleEndedIterator
                            | StdTrait::ExactSizeIterator
                    )
                )
        });
        let mut generics = vec![
            Generic {
                name: IMPL.to_owned(),
                conforms: Some(protocol.clone()),
            },
            Generic {
                name: FORM.to_owned(),
                conforms: iterated
                    .then(|| Runtime::Iter.ty(vec![SwiftType::named(FORM_ITEM, &[])])),
            },
            Generic {
                name: FORM_ITEM.to_owned(),
                conforms: None,
            },
            Generic {
                name: caller_form(VALUE),
                conforms: None,
            },
        ];
        generics.extend(members.iter().map(|member| Generic {
            name: member_form(member),
            conforms: None,
        }));
        generics.extend(members.iter().map(|member| Generic {
            name: caller_form(member),
            conforms: None,
        }));
        Some(Declaration::Witness {
            name: forwarder_name(index),
            generics,
            conforms: vec![protocol],
            requirements: Vec::new(),
            members: forwarded,
        })
    }

    /// The witness at the forwarder's form of `bound`, a supertrait whose impl's witness, at the
    /// caller's form, is `caller`, as a bound on the impl's own iterator is
    /// (`handed/iterated/converted.rs`): the elements of an `AsRef<[T]>` are what the trait names
    /// them as, which names none of its parameters.
    fn form_supertrait(
        &self,
        bound: &TraitRef,
        caller: SwiftType,
        place: SpanId,
    ) -> Option<SwiftType> {
        let element = if bound.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
            && let Some(Type::Slice(element)) = bound.types().next()
        {
            let mut named = Vec::new();
            element.collect_parameters(&mut named);
            if !named.is_empty() {
                return self.unsupported(
                    Some(place),
                    "an `AsRef<[T]>` supertrait of a trait of the crate's whose elements name its parameters, bounding a trait object's method on a form of a type the caller holds otherwise",
                );
            }
            Some(self.swift_type(element, Some(place))?)
        } else {
            None
        };
        let form = ImplForm {
            form: SwiftType::named(FORM, &[]),
            item: Some(SwiftType::named(FORM_ITEM, &[])),
            caller: SwiftType::named(&caller_form(VALUE), &[]),
        };
        self.form_witness(&form, (bound, &caller), element.as_ref(), &[], place)
    }

    /// The converted forwarders the module declares.
    pub(crate) fn converted_forwarder_declarations(&self) -> Vec<Declaration> {
        self.converted_forwarders
            .take()
            .into_iter()
            .filter_map(|forwarder| forwarder.declaration)
            .collect()
    }
}
