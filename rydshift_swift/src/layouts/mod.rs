//! The layouts generic code is handed (`rydshift_ir::layout`). A function is handed each layout it
//! needs after its const parameters: one that must be there as a type parameter `Layout<index>`,
//! of the runtime's `TypeLayoutKind`, and its metatype, and one that may be missing as an optional
//! `SortLayout`. A witness is generic at each layout its impl's record must be handed, which the
//! proof that selects it hands on, and a member reads the layouts its record hands it from those
//! (`LayoutScope`), and those its trait's method's own type parameters build from what each call
//! of the method hands it (`required.rs`).

use rydshift_ir::layout::{ArgumentLayout, LayoutSite, TypeLayout};
use rydshift_ir::symbol::{SpanId, SymbolId};

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression, Generic, Literal, Param, Type};
use known::{known_layout, sort_layout_kind};
use required::{required_kind_parameter, required_parameter};

mod known;
mod required;

/// What refuses a layout a site hands on where nothing hands it to the code the site is in.
const UNHANDED: &str = "a sort in generic code, which is handed the layout it sorts by";

/// What refuses a layout that may be missing where only a type can hand it on.
const MAY_MISS_KIND: &str = "a layout that may be missing, which only a hash map's growth reads, handed on through a witness";

/// The parameter of the layout at `index` among those a function needs.
fn layout_parameter(index: usize) -> String {
    format!("layout{index}")
}

/// The type parameter of the layout at `index` among those a function or a witness is handed.
fn layout_kind_parameter(index: usize) -> Type {
    Type::Named {
        path: vec![layout_kind_generic(index).name],
        arguments: Vec::new(),
    }
}

/// The declaration of the type parameter of the layout at `index`.
fn layout_kind_generic(index: usize) -> Generic {
    Generic {
        name: format!("Layout{index}"),
        conforms: Some(Runtime::TypeLayoutKind.ty(Vec::new())),
    }
}

/// What a site's layouts are read in: the code a layout it hands on as `Need` is one of.
#[derive(Clone, Debug)]
pub(crate) enum LayoutScope {
    /// A function, handed its own: whether each must be.
    Function(Vec<bool>),
    /// What a witness declares beside its members: it is generic at each its impl's record must
    /// be handed, the impl's needs.
    Witness(Vec<bool>),
    /// A member of a witness: its own needs are what the impl's record hands it, `site`, of the
    /// witness's, `witness`.
    Member {
        site: Vec<ArgumentLayout>,
        witness: Vec<bool>,
    },
    /// Code handed none.
    None,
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

/// A layout a site hands on, as the code it is in holds it.
enum Held {
    Known(TypeLayout),
    Unknown,
    /// The type parameter `Layout<index>` of the function or the witness.
    Kind(usize),
    /// The optional parameter `layout<index>` of the function.
    Optional(usize),
    /// The type parameter `Required<index>` of the member or the default that meets a trait's
    /// method, which each call of the method hands.
    Required(usize),
    /// The optional parameter `required<index>` of the same.
    RequiredOptional(usize),
}

impl Lowering<'_, '_> {
    /// The generics and the parameters of the layouts the function being lowered is handed. Declared
    /// first, nothing else in the function takes their names.
    pub(crate) fn layout_params(&mut self) -> (Vec<Generic>, Vec<Param>) {
        let LayoutScope::Function(needs) = self.module.layouts.borrow().clone() else {
            return (Vec::new(), Vec::new());
        };
        let mut generics = Vec::new();
        let mut params = Vec::new();
        for (index, must) in needs.into_iter().enumerate() {
            let ty = match Wanted::from(must) {
                Wanted::Always => {
                    generics.push(layout_kind_generic(index));
                    Type::Metatype(Box::new(layout_kind_parameter(index)))
                }
                Wanted::Possibly => Type::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![Runtime::SortLayout.ty(Vec::new())],
                },
            };
            params.push(Param {
                label: None,
                name: self.fresh(&layout_parameter(index)),
                ty,
                inout: false,
            });
        }
        (generics, params)
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// The layouts the function or the impl `symbol` needs: whether each must be handed.
    pub(crate) fn needed_layouts(&self, symbol: SymbolId) -> Vec<bool> {
        self.context
            .krate
            .layouts_of(symbol.krate)
            .map(|layouts| layouts.needs(symbol).to_vec())
            .unwrap_or_default()
    }

    /// What the record of the impl `implementation` hands its member `function`, in the impl's
    /// layouts: none where it hands it nothing.
    pub(crate) fn member_layouts(
        &self,
        implementation: SymbolId,
        function: SymbolId,
    ) -> Option<&'ir [ArgumentLayout]> {
        let layouts = self.context.krate.layouts_of(implementation.krate)?;
        layouts.site(layouts.member(implementation, function)?)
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
        self.handed_from(handed, needs, span)
    }

    /// What is handed a callee that needs `needs` from `handed`, as the code being generated holds
    /// each.
    pub(crate) fn handed_from(
        &self,
        handed: &[ArgumentLayout],
        needs: &[bool],
        span: SpanId,
    ) -> Option<Vec<Expression>> {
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
            .map(|(layout, must)| match Wanted::from(*must) {
                Wanted::Always => Some(Expression::Metatype(self.layout_kind(layout, span)?)),
                Wanted::Possibly => self.layout_value(layout, Wanted::Possibly, span),
            })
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

    /// The layouts of the type parameters a witness of `implementation` is generic at, from the
    /// site `site` of the proof that selects it: one for each its record must be handed.
    pub(crate) fn witness_layouts(
        &self,
        implementation: SymbolId,
        site: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<Vec<Type>> {
        let needs = self.witness_needs(implementation);
        if needs.is_empty() {
            return Some(Vec::new());
        }
        let Some(site) = site else {
            self.error(
                span,
                "rydshift: the witness of an impl named without the layouts its record is handed",
            );
            return None;
        };
        let handed = self.site_layouts(site, span)?;
        if handed.len() != needs.len() {
            self.error(
                span,
                "rydshift: a proof that hands other than each layout its impl's record needs",
            );
            return None;
        }
        handed
            .iter()
            .zip(&needs)
            .filter(|(_, must)| **must)
            .map(|(layout, _)| self.layout_kind(layout, span))
            .collect()
    }

    /// The layouts a witness of `implementation` is generic at, of what its record needs: none
    /// where it is named plainly (`drops/glues.rs`).
    pub(crate) fn witness_needs(&self, implementation: SymbolId) -> Vec<bool> {
        let plain = self
            .context
            .index
            .implementation(implementation)
            .is_none_or(|implementation| self.named_plainly(implementation));
        if plain {
            return Vec::new();
        }
        self.needed_layouts(implementation)
    }

    /// The type parameters of the layouts a witness of `implementation` is generic at.
    pub(crate) fn witness_layout_generics(&self, implementation: SymbolId) -> Vec<Generic> {
        self.witness_needs(implementation)
            .into_iter()
            .enumerate()
            .filter(|(_, must)| *must)
            .map(|(index, _)| layout_kind_generic(index))
            .collect()
    }

    /// The layouts of the witness of `implementation` a direct call of its method `method` names,
    /// from what the call's site hands the method: each the record needs is one the record hands
    /// the method.
    pub(crate) fn called_witness_layouts(
        &self,
        implementation: SymbolId,
        method: SymbolId,
        site: Option<LayoutSite>,
        span: SpanId,
    ) -> Option<Vec<Type>> {
        let needs = self.witness_needs(implementation);
        if !needs.iter().any(|must| *must) {
            return Some(Vec::new());
        }
        let member = self
            .member_layouts(implementation, method)
            .unwrap_or_default();
        let handed: &[ArgumentLayout] = match site {
            Some(site) => self.site_layouts(site, span)?,
            None => &[],
        };
        let mut kinds = Vec::new();
        for (index, _) in needs.iter().enumerate().filter(|(_, must)| **must) {
            let position = member
                .iter()
                .position(|layout| *layout == ArgumentLayout::Need(index));
            let Some(layout) = position.and_then(|position| handed.get(position)) else {
                return self.unsupported(
                    Some(span),
                    "a call of a method of an impl whose other methods need a layout this one is not handed",
                );
            };
            kinds.push(self.layout_kind(layout, span)?);
        }
        Some(kinds)
    }

    /// What the site `site` hands on.
    pub(crate) fn site_layouts(
        &self,
        site: LayoutSite,
        span: SpanId,
    ) -> Option<&'ir [ArgumentLayout]> {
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

    /// The first layout the site `site` hands on, as a type: what a proof that writes the name of
    /// the type it is handed hands on.
    pub(crate) fn handed_type_name(&self, site: LayoutSite, span: SpanId) -> Option<Type> {
        match self.site_layouts(site, span)?.first() {
            Some(ArgumentLayout::Known(layout)) => Some(self.type_name_witness(&layout.name)),
            Some(layout) => self.layout_kind(layout, span),
            None => {
                self.error(
                    span,
                    "rydshift: a type's name handed on by a site that has none",
                );
                None
            }
        }
    }

    /// `layout`, a layout a site hands on, as the code being generated holds it.
    fn held(&self, layout: &ArgumentLayout, span: SpanId) -> Option<Held> {
        let index = match layout {
            ArgumentLayout::Known(known) => return Some(Held::Known(known.clone())),
            ArgumentLayout::Unknown => return Some(Held::Unknown),
            ArgumentLayout::Requirement(position) => {
                return match self
                    .required
                    .borrow()
                    .get(*position)
                    .copied()
                    .map(Wanted::from)
                {
                    Some(Wanted::Always) => Some(Held::Required(*position)),
                    Some(Wanted::Possibly) => Some(Held::RequiredOptional(*position)),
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
        let (needs, function) = match &scope {
            LayoutScope::Function(needs) => (needs, true),
            LayoutScope::Witness(needs) => (needs, false),
            // What the record hands no member is built of the member's own type parameters.
            LayoutScope::Member { site, witness } => {
                let Some(handed) = site
                    .get(index)
                    .filter(|handed| **handed != ArgumentLayout::Unknown)
                else {
                    return self.unsupported(Some(span), UNHANDED);
                };
                let outer = self.layouts.replace(LayoutScope::Witness(witness.clone()));
                let held = self.held(handed, span);
                self.layouts.replace(outer);
                return held;
            }
            LayoutScope::None => return self.unsupported(Some(span), UNHANDED),
        };
        match needs.get(index).copied().map(Wanted::from) {
            Some(Wanted::Always) => Some(Held::Kind(index)),
            Some(Wanted::Possibly) if function => Some(Held::Optional(index)),
            Some(Wanted::Possibly) => self.unsupported(Some(span), MAY_MISS_KIND),
            None if needs.is_empty() => self.unsupported(Some(span), UNHANDED),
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
        match self.held(layout, span)? {
            Held::Known(known) => Some(Runtime::SortLayout.ty(Vec::new()).member(
                "Named",
                vec![
                    sort_layout_kind(&known),
                    self.type_name_witness(&known.name),
                ],
            )),
            Held::Kind(index) => Some(layout_kind_parameter(index)),
            Held::Required(index) => Some(required_kind_parameter(index)),
            Held::Unknown => {
                self.error(
                    span,
                    "rydshift: a layout that may be missing handed where one must be",
                );
                None
            }
            Held::Optional(_) | Held::RequiredOptional(_) => {
                self.unsupported(Some(span), MAY_MISS_KIND)
            }
        }
    }

    /// `layout` as a value of what is handed where it is `wanted`.
    fn layout_value(
        &self,
        layout: &ArgumentLayout,
        wanted: Wanted,
        span: SpanId,
    ) -> Option<Expression> {
        let may_miss = "rydshift: a layout that may be missing handed where one must be";
        match self.held(layout, span)? {
            Held::Known(known) => Some(known_layout(&known)),
            Held::Kind(index) => {
                Some(Expression::TypeName(layout_kind_parameter(index)).member("layout"))
            }
            Held::Required(index) => {
                Some(Expression::TypeName(required_kind_parameter(index)).member("layout"))
            }
            Held::Unknown | Held::Optional(_) | Held::RequiredOptional(_)
                if wanted == Wanted::Always =>
            {
                self.error(span, may_miss);
                None
            }
            Held::Unknown => Some(Expression::Literal(Literal::Nil)),
            Held::Optional(index) => Some(Expression::Name(layout_parameter(index))),
            Held::RequiredOptional(index) => Some(Expression::Name(required_parameter(index))),
        }
    }
}
