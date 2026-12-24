//! A layout a site hands on as the code being generated holds it, and as the type it is handed
//! as: all of it where it must be there, and what a hash map's growth reads where it may be
//! missing.

use rydshift_ir::layout::{ArgumentLayout, TypeLayout};
use rydshift_ir::symbol::SpanId;

use super::required::required_kind_parameter;
use super::{LayoutScope, MAY_MISS, Wanted, layout_kind_parameter};
use crate::SwiftCodegen;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::Type;

/// A layout a site hands on, as the code it is in holds it.
pub(super) enum Held {
    Known(Box<TypeLayout>),
    /// The module's enum that composes it, of what the code it is composed in holds: all of it
    /// where each part must be there, and only what a hash map's growth reads where one may be
    /// missing.
    Composed {
        kind: Type,
        wanted: Wanted,
    },
    Unknown,
    /// The layout of a type that does not exist where it is handed, which nothing reads.
    Unread,
    /// A type parameter of the code: `Layout<index>` of the function or the witness, or
    /// `Required<index>` of the member or the default that meets a trait's method, which each
    /// call of the method hands; of all of it or only of what a hash map's growth reads.
    Parameter {
        kind: Type,
        wanted: Wanted,
    },
}

impl SwiftCodegen<'_> {
    /// `layout`, a layout a site hands on, as the code being generated holds it.
    pub(super) fn held(&self, layout: &ArgumentLayout, span: SpanId) -> Option<Held> {
        let index = match layout {
            ArgumentLayout::Known(known) => return Some(Held::Known(known.clone())),
            ArgumentLayout::Composed(composed) => {
                return self
                    .composed_layout_kind(composed, span)
                    .map(|(kind, wanted)| Held::Composed { kind, wanted });
            }
            ArgumentLayout::Tabled(key) => {
                return self
                    .tabled_layout_kind(key, span)
                    .map(|kind| Held::Composed {
                        kind,
                        wanted: Wanted::Always,
                    });
            }
            ArgumentLayout::Framed { member, position } => {
                return Some(Held::Composed {
                    kind: self.framed_layout_kind(*member, *position),
                    wanted: Wanted::Always,
                });
            }
            ArgumentLayout::Unknown => return Some(Held::Unknown),
            ArgumentLayout::Unread => return Some(Held::Unread),
            ArgumentLayout::Requirement(position) => {
                return match self
                    .required
                    .borrow()
                    .get(*position)
                    .copied()
                    .map(Wanted::from)
                {
                    Some(wanted) => Some(Held::Parameter {
                        kind: required_kind_parameter(*position),
                        wanted,
                    }),
                    None => {
                        self.error(
                            span,
                            "rydshift: a layout a call of a trait's method hands, read where nothing meets the method",
                        );
                        None
                    }
                };
            }
            ArgumentLayout::Need(index) => *index,
        };
        let scope = self.layouts.borrow().clone();
        let needs = match &scope {
            LayoutScope::Function(needs) | LayoutScope::Witness(needs) => needs,
            // What the record hands no member is built of the member's own type parameters.
            LayoutScope::Member { site, witness } => {
                let Some(handed) = site
                    .get(index)
                    .filter(|handed| **handed != ArgumentLayout::Unknown)
                else {
                    self.error(
                        span,
                        "rydshift: a site that hands on a layout its item is not handed",
                    );
                    return None;
                };
                let outer = self.layouts.replace(LayoutScope::Witness(witness.clone()));
                let held = self.held(handed, span);
                self.layouts.replace(outer);
                return held;
            }
            LayoutScope::None => {
                self.error(
                    span,
                    "rydshift: a site that hands on a layout its item is not handed",
                );
                return None;
            }
        };
        match needs.get(index).copied().map(Wanted::from) {
            Some(wanted) => Some(Held::Parameter {
                kind: layout_kind_parameter(index),
                wanted,
            }),
            None if needs.is_empty() => {
                self.error(
                    span,
                    "rydshift: a site that hands on a layout its item is not handed",
                );
                None
            }
            None => {
                self.error(
                    span,
                    "rydshift: a site that hands on a layout its item is not handed",
                );
                None
            }
        }
    }

    /// `layout` as a type, which must be there: the runtime's of what is known of it, or the type
    /// parameter it is handed as.
    pub(crate) fn layout_kind(&self, layout: &ArgumentLayout, span: SpanId) -> Option<Type> {
        let held = self.held(layout, span)?;
        self.held_layout_kind(held, span)
    }

    /// `held` as a type, which must be there.
    pub(super) fn held_layout_kind(&self, held: Held, span: SpanId) -> Option<Type> {
        match held {
            Held::Known(known) => Some(self.known_layout_kind(&known)),
            Held::Unread => Some(Runtime::Layout(LayoutName::UnreadLayout).ty(Vec::new())),
            Held::Composed {
                kind,
                wanted: Wanted::Always,
            }
            | Held::Parameter {
                kind,
                wanted: Wanted::Always,
            } => Some(kind),
            Held::Unknown
            | Held::Composed {
                wanted: Wanted::Possibly,
                ..
            }
            | Held::Parameter {
                wanted: Wanted::Possibly,
                ..
            } => {
                self.error(span, MAY_MISS);
                None
            }
        }
    }

    /// `layout` as a type of what a hash map's growth reads of it, the layout of its entries,
    /// where it may be missing.
    pub(crate) fn growth_kind(&self, layout: &ArgumentLayout, span: SpanId) -> Option<Type> {
        let held = self.held(layout, span)?;
        Some(self.held_growth_kind(held))
    }

    /// `held` as a type of what a hash map's growth reads of it.
    pub(super) fn held_growth_kind(&self, held: Held) -> Type {
        let items = |name: &str, arguments: Vec<Type>| {
            Runtime::TableItems.ty(Vec::new()).member(name, arguments)
        };
        match held {
            Held::Known(known) => items("Of", vec![self.known_layout_kind(&known)]),
            Held::Unknown | Held::Unread => items("Missing", Vec::new()),
            Held::Composed {
                kind,
                wanted: Wanted::Always,
            }
            | Held::Parameter {
                kind,
                wanted: Wanted::Always,
            } => items("Of", vec![kind]),
            Held::Composed {
                kind,
                wanted: Wanted::Possibly,
            }
            | Held::Parameter {
                kind,
                wanted: Wanted::Possibly,
            } => kind,
        }
    }

    /// Whether `held` must be there.
    pub(super) fn held_wanted(held: &Held) -> Wanted {
        match held {
            Held::Known(_) | Held::Unread => Wanted::Always,
            Held::Unknown => Wanted::Possibly,
            Held::Composed { wanted, .. } | Held::Parameter { wanted, .. } => *wanted,
        }
    }

    /// `layout` as a type of what is handed where it is `wanted`.
    pub(super) fn wanted_kind(
        &self,
        layout: &ArgumentLayout,
        wanted: Wanted,
        span: SpanId,
    ) -> Option<Type> {
        match wanted {
            Wanted::Always => self.layout_kind(layout, span),
            Wanted::Possibly => self.growth_kind(layout, span),
        }
    }
}
