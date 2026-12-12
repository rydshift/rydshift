//! What a body's code that Swift declares outside the function it is of is generic at: an async
//! block's machine, and the holder an address is read from. A trait's default is in the extension
//! of its protocol, whose `Self` and the names declared in the protocol nothing outside it has:
//! what is declared there is generic at the witness too.

use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::Trait;

use super::Lowering;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::swift::retyped::retype_declaration;
use crate::swift::{Declaration, Generic, Param, Requirement, Type as SwiftType};
use crate::witnesses::associated::{associated_bound_member, bound_member};

/// The generic parameter that is the witness a trait's default runs in.
pub(crate) const SELF_WITNESS: &str = "SelfWitness";

/// The generic and value context a generated async machine receives from its maker.
#[derive(Clone)]
pub(crate) struct MachineScope {
    pub(crate) generics: Vec<Generic>,
    pub(crate) requirements: Vec<Requirement>,
    pub(crate) inputs: Vec<Param>,
    /// The protocol whose extension the function is in, for a trait's default.
    pub(crate) conforming: Option<Conforming>,
}

/// What code beside the module's functions is generic at, as a function's own.
#[derive(Clone, Copy, Default)]
pub(crate) struct CodeScope<'scope> {
    generics: &'scope [Generic],
    requirements: &'scope [Requirement],
    conforming: Option<&'scope Conforming>,
}

impl CodeScope<'_> {
    /// The struct `name`, with one stored `field` of `ty`, generic at what the scope is, and the
    /// arguments the scope's code names it at.
    pub(crate) fn holder(
        self,
        name: String,
        field: &str,
        ty: &SwiftType,
    ) -> (Declaration, Vec<SwiftType>) {
        let arguments = self
            .conforming
            .map(|_| SwiftType::Conforming)
            .into_iter()
            .chain(
                self.generics
                    .iter()
                    .map(|generic| SwiftType::named(&generic.name, &[])),
            )
            .collect();
        let mut declaration = Declaration::GenericStruct {
            name,
            generics: self
                .conforming
                .map(Conforming::generic)
                .into_iter()
                .chain(self.generics.iter().cloned())
                .collect(),
            conforms: Vec::new(),
            requirements: self.requirements.to_vec(),
            members: vec![Declaration::Stored {
                name: field.to_owned(),
                ty: ty.clone(),
            }],
        };
        if let Some(conforming) = self.conforming {
            retype_declaration(&mut declaration, &|ty| {
                conforming.outside(ty, self.generics)
            });
        }
        (declaration, arguments)
    }
}

impl Lowering<'_, '_> {
    /// What the function being lowered is generic at.
    pub(crate) fn code_scope(&self) -> CodeScope<'_> {
        self.machine_scope
            .as_ref()
            .map_or_else(CodeScope::default, |scope| CodeScope {
                generics: &scope.generics,
                requirements: &scope.requirements,
                conforming: scope.conforming.as_ref(),
            })
    }
}

/// The protocol a trait's default is an extension of, and the names only that extension has.
#[derive(Clone)]
pub(crate) struct Conforming {
    protocol: SwiftType,
    /// Each name the protocol declares, as the witness's own.
    members: Vec<(String, SwiftType)>,
}

impl Conforming {
    /// The witness as a generic parameter.
    pub(crate) fn generic(&self) -> Generic {
        Generic {
            name: SELF_WITNESS.to_owned(),
            conforms: Some(self.protocol.clone()),
        }
    }

    /// `ty`, written in the extension, as code generic at the witness and at `generics` writes it.
    pub(crate) fn outside(&self, ty: &SwiftType, generics: &[Generic]) -> SwiftType {
        let members: Vec<(String, SwiftType)> = self
            .members
            .iter()
            .filter(|(name, _)| generics.iter().all(|generic| generic.name != *name))
            .cloned()
            .collect();
        ty.substituted(&members)
            .conforming_as(&SwiftType::named(SELF_WITNESS, &[]))
    }
}

impl SwiftCodegen<'_> {
    /// The extension a default of `trait_item` is in.
    pub(crate) fn default_scope(&self, trait_item: &Trait) -> Option<Conforming> {
        let path = self
            .context
            .index
            .path(self.context.krate, trait_item.symbol)?;
        let mut names = vec![VALUE.to_owned()];
        names.extend((0..trait_item.generics.bounds.len()).map(bound_member));
        names.extend(
            trait_item
                .generics
                .params
                .iter()
                .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
                .map(|param| self.trait_parameter_name(trait_item, &param.id)),
        );
        for declared in &trait_item.associated_types {
            let name = self.associated_name(&declared.id)?;
            names.extend(
                (0..declared.bounds.len()).map(|position| associated_bound_member(&name, position)),
            );
            names.push(name);
        }
        let witness = SwiftType::named(SELF_WITNESS, &[]);
        Some(Conforming {
            protocol: SwiftType::Named {
                path,
                arguments: Vec::new(),
            },
            members: names
                .into_iter()
                .map(|name| {
                    let member = witness.clone().member(&name, Vec::new());
                    (name, member)
                })
                .collect(),
        })
    }
}
