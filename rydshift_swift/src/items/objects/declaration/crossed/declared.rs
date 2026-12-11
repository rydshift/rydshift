//! The declaration of a crossed conformer: the struct, generic at the types the object fixes on
//! each side and at its slots, that holds the original object.

use super::super::placed::forwarded_placed_members;
use super::{CROSSED_ORIGINAL, Declared, ORIGINAL, crossed_object_name, original_name};
use crate::SwiftCodegen;
use crate::items::objects::shape::ObjectShape;
use crate::items::traits::erased_associated::erased_value;
use crate::runtime::Runtime;
use crate::swift::{Declaration, Expression, Generic, Statement, Type as SwiftType};

impl<'ir> SwiftCodegen<'ir> {
    pub(super) fn crossed_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        declared: Declared,
        index: usize,
    ) -> Option<Declaration> {
        let (mut protocol, protocol_name) =
            self.object_protocol_name(shape.symbol, Some(declared.span))?;
        protocol.push(protocol_name);
        let originals = shape
            .associated
            .iter()
            .map(|associated| original_name(&associated.name));
        let generics: Vec<Generic> = shape
            .associated
            .iter()
            .map(|associated| associated.name.clone())
            .chain(originals.clone())
            .map(|name| Generic {
                name,
                conforms: None,
            })
            .chain(declared.slot_generics)
            .collect();
        let mut members = vec![Declaration::Stored {
            name: ORIGINAL.to_owned(),
            ty: SwiftType::Existential(Box::new(SwiftType::Named {
                path: protocol.clone(),
                arguments: originals.map(|name| SwiftType::named(&name, &[])).collect(),
            })),
        }];
        // Crossed back to the original's side, the conformer is the object it holds.
        members.push(Declaration::Computed {
            name: CROSSED_ORIGINAL.to_owned(),
            ty: erased_value(),
            get: vec![Statement::Return(Some(
                Expression::SelfValue.member(ORIGINAL),
            ))],
            set: None,
        });
        members.extend(forwarded_placed_members(ORIGINAL));
        members.extend(declared.stored);
        members.extend(declared.functions);
        Some(Declaration::GenericStruct {
            name: crossed_object_name(index),
            generics,
            conforms: vec![
                SwiftType::Named {
                    path: protocol,
                    arguments: Vec::new(),
                },
                Runtime::CrossedConformer.ty(Vec::new()),
            ],
            requirements: declared.slot_requirements,
            members,
        })
    }
}
