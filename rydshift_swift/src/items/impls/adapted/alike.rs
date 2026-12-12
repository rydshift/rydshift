//! Whether an impl's method declares what its requirement does under other names.

use crate::swift::{Function as SwiftFunction, Type as SwiftType};

/// Whether `own` declares what `required` does with its generic parameters named each as the
/// requirement's in the same place, and the witness's `Value` the impl's type `value`: Swift
/// meets a requirement whatever its parameters are named.
pub(super) fn renamed_alike(
    required: &SwiftFunction,
    own: &SwiftFunction,
    value: &SwiftType,
) -> bool {
    if required.is_static != own.is_static
        || required.generics.len() != own.generics.len()
        || required.params.len() != own.params.len()
        || required.requirements.len() != own.requirements.len()
    {
        return false;
    }
    let names: Vec<(String, String)> = own
        .generics
        .iter()
        .zip(&required.generics)
        .map(|(own, required)| (own.name.clone(), required.name.clone()))
        .collect();
    let values = [("Value".to_owned(), value.clone())];
    let alike = |own: &SwiftType, required: &SwiftType| {
        own.renamed(&names).substituted(&values) == required.substituted(&values)
    };
    own.generics
        .iter()
        .zip(&required.generics)
        .all(
            |(own, required)| match (&own.conforms, &required.conforms) {
                (Some(own), Some(required)) => alike(own, required),
                (None, None) => true,
                (Some(_), None) | (None, Some(_)) => false,
            },
        )
        && own
            .params
            .iter()
            .zip(&required.params)
            .all(|(own, required)| {
                own.label == required.label
                    && own.inout == required.inout
                    && own.escaping == required.escaping
                    && alike(&own.ty, &required.ty)
            })
        && match (&own.throws, &required.throws) {
            (Some(own), Some(required)) => alike(&own.ty, &required.ty),
            (None, None) => true,
            (Some(_), None) | (None, Some(_)) => false,
        }
        && alike(&own.output, &required.output)
        && own
            .requirements
            .iter()
            .zip(&required.requirements)
            .all(|(own, required)| {
                own.relation == required.relation
                    && alike(&own.left, &required.left)
                    && alike(&own.right, &required.right)
            })
}
