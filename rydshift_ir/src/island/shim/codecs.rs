//! The codecs written beside the structs and enums that cross, one module of them in each module
//! that declares one.

use std::collections::BTreeMap;

use super::super::classification::homes::Place;
use super::super::classification::records::{Celled, Record, RecordCodec, RecordCrossing};
use super::super::manifest::{Injection, Position};
use super::bridged::{bridged_impls, host_wire, relayed_impls};
use super::lent::{kept_codec, lent_codec, lent_forgetting};
use super::records::{
    borrowing_decoding, borrowing_giving, record_decoding, record_encoding, record_forgetting,
    record_giving,
};
use super::relays::Declaring;
use super::wide::wide_codec;
use super::{CODECS_MODULE, WIRE_MODULE};
use crate::adt::Pointer;

/// The codecs of the structs and enums written into one module, in one line as the exports
/// are: each half its type crosses by.
pub fn codecs_module(records: &[&Record]) -> String {
    // The records of one call are written at one place, which inside a function's body is among
    // the items of a block.
    let declaring = match records.first().map(|record| record.place.position) {
        Some(Position::Block(_)) => Declaring::block(),
        Some(
            Position::Brace(_)
            | Position::After(_)
            | Position::End
            | Position::IslandValuesModule
            | Position::IslandValues,
        )
        | None => Declaring::named(),
    };
    let (opened, closed) = declaring.opened(CODECS_MODULE);
    let mut source = opened;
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
                    source.push_str(&lent_codec(record, shape, 0));
                }
            }
            RecordCodec::Fields {
                shape,
                crossing:
                    RecordCrossing::Borrowing {
                        lifetimes, cells, ..
                    },
            } => {
                // A cell holding one reads it, writes it and lends it whole.
                let celled = *cells == Celled::Held;
                if gives || celled {
                    source.push_str(&borrowing_giving(record, shape, *lifetimes));
                    source.push(' ');
                }
                if lends || celled {
                    source.push_str(&lent_codec(record, shape, *lifetimes));
                    source.push(' ');
                    source.push_str(&lent_forgetting(record, shape, *lifetimes));
                    source.push(' ');
                }
                if celled {
                    source.push_str(&borrowing_decoding(record, shape, *lifetimes));
                }
            }
            RecordCodec::Kept {
                lifetimes,
                value,
                pointer: Pointer::Thin,
                instances,
            } => {
                source.push_str(&kept_codec(record, *lifetimes, *value, *instances));
            }
            RecordCodec::Kept {
                pointer: Pointer::Wide,
                ..
            } => {
                let wire = format!("crate::{WIRE_MODULE}");
                source.push_str(&wide_codec(record, (&wire, &wire)));
            }
            RecordCodec::Bridged { host, .. } => {
                let (own, host) = (format!("crate::{WIRE_MODULE}"), host_wire(host));
                source.push_str(&bridged_impls(record, (&own, &host), gives, lends));
            }
        }
        source.push_str(&relayed_impls(record));
        source.push(' ');
    }
    source.push_str(closed);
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
