//! A requirement a forwarding enum meets, with its own generics named apart from the enum's.

use crate::swift::{Function, Generic, Param, Requirement, Type as SwiftType};

/// `function` with each generic parameter of its own that one of `generics` names renamed apart
/// from them, in its parameters, what it gives and its `where` clause.
pub(super) fn apart_from(function: &Function, generics: &[Generic]) -> Function {
    let taken = |name: &str| {
        generics.iter().any(|generic| generic.name == name)
            || function.generics.iter().any(|generic| generic.name == name)
    };
    let names: Vec<(String, String)> = function
        .generics
        .iter()
        .filter(|own| generics.iter().any(|generic| generic.name == own.name))
        .map(|own| {
            let mut renamed = format!("{}Own", own.name);
            while taken(&renamed) {
                renamed.push_str("Own");
            }
            (own.name.clone(), renamed)
        })
        .collect();
    if names.is_empty() {
        return function.clone();
    }
    let renames: Vec<(String, SwiftType)> = names
        .iter()
        .map(|(name, renamed)| (name.clone(), SwiftType::named(renamed, &[])))
        .collect();
    let renamed = |ty: &SwiftType| ty.substituted(&renames);
    Function {
        generics: function
            .generics
            .iter()
            .map(|own| Generic {
                name: names
                    .iter()
                    .find(|(name, _)| *name == own.name)
                    .map_or_else(|| own.name.clone(), |(_, renamed)| renamed.clone()),
                conforms: own.conforms.as_ref().map(renamed),
            })
            .collect(),
        params: function
            .params
            .iter()
            .map(|param| Param {
                ty: renamed(&param.ty),
                ..param.clone()
            })
            .collect(),
        output: renamed(&function.output),
        requirements: function
            .requirements
            .iter()
            .map(|requirement| Requirement {
                left: renamed(&requirement.left),
                right: renamed(&requirement.right),
                ..requirement.clone()
            })
            .collect(),
        ..function.clone()
    }
}
