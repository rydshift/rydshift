//! The layouts generic code is handed (`rydshift_ir::layout`). A function of a module or of a
//! type's own impl takes a parameter of each layout it needs (`layout<index>`), after its const
//! parameters, and a call hands it what the call's site settled. A member of a witness is handed
//! none, as a protocol's requirement takes no more, so a sort in one that reads a layout it would
//! be handed is refused.

use rydshift_ir::layout::{ArgumentLayout, LayoutSite, TypeLayout};
use rydshift_ir::symbol::{SpanId, SymbolId};

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Argument, Expression, Literal, Param, Type};

/// What refuses a layout a site hands on where nothing hands it to the code the site is in.
const UNHANDED: &str = "a sort in generic code, which is handed the layout it sorts by";

/// The parameter of the layout at `index` among those a function needs.
fn layout_parameter(index: usize) -> String {
    format!("layout{index}")
}

/// Whether a layout must be there, or may be missing where nothing can hand it: only a hash
/// map's growth reads one that may be.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Wanted {
    Always,
    Possibly,
}

impl From<bool> for Wanted {
    fn from(must: bool) -> Self {
        if must {
            Wanted::Always
        } else {
            Wanted::Possibly
        }
    }
}

/// The runtime's `SortLayout` of `layout`.
fn known_layout(layout: &TypeLayout) -> Expression {
    let flag = |value: bool| Expression::Literal(Literal::Bool(value));
    Runtime::SortLayout.value().call_with(vec![
        Argument {
            label: Some("size".to_owned()),
            value: Expression::Typed {
                literal: Literal::Integer {
                    magnitude: u128::from(layout.size),
                    negative: false,
                },
                ty: Type::named("Swift", &["Int"]),
            },
        },
        Argument {
            label: Some("copy".to_owned()),
            value: flag(layout.copy),
        },
        Argument {
            label: Some("freeze".to_owned()),
            value: flag(layout.freeze),
        },
    ])
}

impl Lowering<'_, '_> {
    /// The parameters of the layouts the function being lowered is handed, an optional one where
    /// it may be missing. Declared first, nothing else in the function takes their names.
    pub(crate) fn layout_params(&mut self) -> Vec<Param> {
        let needs = self.module.layouts.borrow().clone();
        needs
            .into_iter()
            .enumerate()
            .map(|(index, must)| {
                let layout = Runtime::SortLayout.ty(Vec::new());
                Param {
                    label: None,
                    name: self.fresh(&layout_parameter(index)),
                    ty: match Wanted::from(must) {
                        Wanted::Always => layout,
                        Wanted::Possibly => Type::Named {
                            path: vec!["Swift".to_owned(), "Optional".to_owned()],
                            arguments: vec![layout],
                        },
                    },
                    inout: false,
                }
            })
            .collect()
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The layouts the function `symbol` needs: whether each must be handed.
    pub(crate) fn needed_layouts(&self, symbol: SymbolId) -> Vec<bool> {
        self.context
            .krate
            .layouts_of(symbol.krate)
            .map(|layouts| layouts.needs(symbol).to_vec())
            .unwrap_or_default()
    }

    /// What a call hands its callee, which needs `needs`, from the call's site.
    pub(crate) fn handed_layouts(
        &self,
        site: Option<LayoutSite>,
        needs: &[bool],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
        if needs.is_empty() {
            return Some(Vec::new());
        }
        let handed: &[ArgumentLayout] = match site {
            Some(site) => self.site_layouts(site, span)?,
            None => &[],
        };
        if handed.len() != needs.len() {
            self.error(
                span,
                "rydshift: a call that hands other than each layout its callee needs",
            );
            return None;
        }
        handed
            .iter()
            .zip(needs)
            .map(|(layout, must)| self.layout_value(layout, Wanted::from(*must), span))
            .collect()
    }

    /// The layout at `position` among what the site `site` hands a sort, which must be there.
    pub(crate) fn sorted_layout(
        &self,
        site: Option<LayoutSite>,
        position: usize,
        span: SpanId,
    ) -> Option<Expression> {
        let missing = "rydshift: a sort without the layout it sorts by";
        let Some(site) = site else {
            self.error(span, missing);
            return None;
        };
        match self.site_layouts(site, span)?.get(position) {
            Some(ArgumentLayout::Unknown) => self.unsupported(Some(span), UNHANDED),
            Some(layout) => self.layout_value(layout, Wanted::Always, span),
            None => {
                self.error(span, missing);
                None
            }
        }
    }

    /// What the site `site` hands on.
    fn site_layouts(&self, site: LayoutSite, span: SpanId) -> Option<&'ir [ArgumentLayout]> {
        let handed = self
            .context
            .krate
            .layouts_of(site.krate)
            .and_then(|layouts| layouts.site(site.index));
        if handed.is_none() {
            self.error(span, "rydshift: a site of layouts its crate does not have");
        }
        handed
    }

    /// `layout` as what is handed where it is `wanted`.
    fn layout_value(
        &self,
        layout: &ArgumentLayout,
        wanted: Wanted,
        span: SpanId,
    ) -> Option<Expression> {
        let may_miss = "rydshift: a layout that may be missing handed where one must be";
        match layout {
            ArgumentLayout::Known(known) => Some(known_layout(known)),
            ArgumentLayout::Unknown => match wanted {
                Wanted::Possibly => Some(Expression::Literal(Literal::Nil)),
                Wanted::Always => {
                    self.error(span, may_miss);
                    None
                }
            },
            ArgumentLayout::Need(index) => {
                let handed = self.layouts.borrow().get(*index).copied();
                match handed.map(Wanted::from) {
                    Some(Wanted::Always) => Some(Expression::Name(layout_parameter(*index))),
                    Some(Wanted::Possibly) if wanted == Wanted::Possibly => {
                        Some(Expression::Name(layout_parameter(*index)))
                    }
                    Some(Wanted::Possibly) => {
                        self.error(span, may_miss);
                        None
                    }
                    None if self.layouts.borrow().is_empty() => {
                        self.unsupported(Some(span), UNHANDED)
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
        }
    }
}
