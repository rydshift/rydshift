//! The codecs written beside the structs and enums that cross, one module of them in each module
//! that declares one.

use std::collections::BTreeMap;

use super::super::classification::homes::Place;
use super::super::classification::records::{Record, RecordCodec, RecordCrossing};
use super::super::manifest::Injection;
use super::bridged::{
    bridged_decoding, bridged_encoding, bridged_forgetting, bridged_giving, host_wire,
};
use super::lent::{kept_copying, lent_codec};
use super::records::{
    borrowing_giving, owned_lending, record_decoding, record_encoding, record_forgetting,
    record_giving,
};
use super::{CODECS_MODULE, WIRE_MODULE};

/// The codecs of the structs and enums written into one module, in one line as the exports
/// are: each half its type crosses by.
pub fn codecs_module(records: &[&Record]) -> String {
    let mut source = format!("mod {CODECS_MODULE} {{ ");
    for record in records {
        let gives = record.crossing().ways().gives();
        let lends = record.crossing().ways().lends();
        match &record.codec {
            RecordCodec::Fields {
                shape,
                crossing: RecordCrossing::Bytes { .. },
            } => {
                if gives {
                    source.push_str(&record_encoding(record, shape));
                    source.push(' ');
                    source.push_str(&record_giving(record, shape));
                    source.push(' ');
                }
                if lends {
                    source.push_str(&record_decoding(record, shape));
                    source.push(' ');
                    source.push_str(&record_forgetting(record, shape));
                    source.push(' ');
                    source.push_str(&owned_lending(record, &format!("crate::{WIRE_MODULE}")));
                }
            }
            RecordCodec::Fields {
                shape,
                crossing: RecordCrossing::Borrowing { lifetimes, .. },
            } => {
                if gives {
                    source.push_str(&borrowing_giving(record, shape, *lifetimes));
                    source.push(' ');
                }
                if lends {
                    source.push_str(&lent_codec(record, shape, *lifetimes));
                }
            }
            RecordCodec::Kept { lifetimes } => {
                source.push_str(&kept_copying(record, *lifetimes));
            }
            RecordCodec::Bridged { .. } => {
                if gives {
                    source.push_str(&bridged_encoding(record));
                    source.push(' ');
                    source.push_str(&bridged_giving(record));
                    source.push(' ');
                }
                if lends {
                    source.push_str(&bridged_decoding(record));
                    source.push(' ');
                    source.push_str(&bridged_forgetting(record));
                    source.push(' ');
                    source.push_str(&owned_lending(record, &host_wire(record)));
                }
            }
        }
        source.push(' ');
    }
    source.push('}');
    source
}

/// What `records` write into the crate they are written into: the codecs of each module's.
pub fn record_injections<'record>(
    records: impl IntoIterator<Item = &'record Record>,
) -> Vec<Injection> {
    let mut modules: BTreeMap<&Place, Vec<&Record>> = BTreeMap::new();
    for record in records {
        modules.entry(&record.place).or_default().push(record);
    }
    modules
        .into_iter()
        .map(|(place, records)| Injection {
            file: place.file.clone(),
            position: place.position,
            source: codecs_module(&records),
        })
        .collect()
}
