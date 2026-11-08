//! Shapes used while dropping the remaining parts of aggregates.

use rydshift_ir::body::{PartStep, StdPayload};
use rydshift_ir::expression::StdField;
use rydshift_ir::std_item::EntryVariant;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::types::Type;

use super::super::adts::standard::{entry_held, std_field_member};
use crate::swift::Expression as SwiftExpression;

/// A stretch of array elements with the same cleanup treatment.
pub(super) enum Run {
    Dropped(std::ops::Range<usize>),
    Kept(usize),
}

/// One variant of a value and the fields it contains.
pub(super) struct Case {
    pub(super) variant: Option<(String, Vec<String>)>,
    pub(super) fields: Vec<(PartStep, Type, SwiftExpression)>,
}

/// Fields of a standard-library struct, each of the type its first argument names.
pub(super) fn std_fields(fields: &[StdField], arguments: &[Type], value: &SwiftExpression) -> Case {
    Case {
        variant: None,
        fields: arguments
            .first()
            .into_iter()
            .flat_map(|held| {
                fields.iter().filter_map(move |field| {
                    Some((
                        PartStep::StdField(*field),
                        held.clone(),
                        value.clone().member(std_field_member(*field)?),
                    ))
                })
            })
            .collect(),
    }
}

/// The entry value each occupied or vacant variant contains.
pub(super) fn entry_parts(
    map: CollectionKind,
    arguments: &[Type],
    value: &SwiftExpression,
) -> Vec<Case> {
    let fields = [
        (StdPayload::Vacant, EntryVariant::Vacant),
        (StdPayload::Occupied, EntryVariant::Occupied),
    ]
    .into_iter()
    .filter_map(|(payload, variant)| {
        Some((
            PartStep::Payload(payload),
            entry_held(map, variant, arguments)?,
            value.clone(),
        ))
    })
    .collect();
    vec![Case {
        variant: None,
        fields,
    }]
}
