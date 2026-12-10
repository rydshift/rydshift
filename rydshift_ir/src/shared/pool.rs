//! The pool a library's shared values are written to: each value's entry in a file of records,
//! and where each is in a file of its own, a fixed width per number, so a reader finds the entry
//! of a number without reading the others. The file of records holds the library's items too, each
//! read where a session names it (`link::store`).

use std::cell::RefCell;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use rustc_hash::FxHashMap;
use serde::Deserialize;

use super::{EntryRead, Kind, Value, reading_pooled};

/// The bytes of where one entry is: its offset in the records, then its length.
const PLACE_WIDTH: usize = 12;

/// The longest record a reader takes: what is longer is not a record this crate wrote.
const LONGEST_RECORD: u32 = 1 << 30;

/// Where a record is in the file of records.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct RecordPlace {
    pub offset: u64,
    pub length: u32,
}

/// A pool being written.
pub(crate) struct Pool {
    records: BufWriter<File>,
    places: BufWriter<File>,
    records_path: PathBuf,
    /// Where the next record starts.
    end: u64,
    numbers: FxHashMap<(Kind, usize), u32>,
}

impl Pool {
    pub(crate) fn create(records: &Path, places: &Path) -> Result<Self, String> {
        let created = |path: &Path| {
            File::create(path)
                .map(BufWriter::new)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))
        };
        Ok(Self {
            records: created(records)?,
            places: created(places)?,
            records_path: records.to_path_buf(),
            end: 0,
            numbers: FxHashMap::default(),
        })
    }

    /// The number the value of `kind` at `place` was pooled as.
    pub(super) fn number(&self, kind: Kind, place: usize) -> Option<u32> {
        self.numbers.get(&(kind, place)).copied()
    }

    /// Pools `entry`, the value of `kind` at `place`, as the next number.
    pub(super) fn add(&mut self, kind: Kind, place: usize, entry: &[u8]) -> Result<u32, String> {
        let number = u32::try_from(self.numbers.len())
            .map_err(|error| format!("more values than can be numbered: {error}"))?;
        let at = self.record(entry)?;
        let mut written = [0u8; 12];
        let (offset, length) = written.split_at_mut(8);
        offset.copy_from_slice(&at.offset.to_le_bytes());
        length.copy_from_slice(&at.length.to_le_bytes());
        self.places.write_all(&written).map_err(|error| {
            format!(
                "cannot write the pool of {}: {error}",
                self.records_path.display()
            )
        })?;
        self.numbers.insert((kind, place), number);
        Ok(number)
    }

    /// Writes `record` as the next of the records, and gives where it is.
    pub(crate) fn record(&mut self, record: &[u8]) -> Result<RecordPlace, String> {
        let length = u32::try_from(record.len())
            .ok()
            .filter(|length| *length <= LONGEST_RECORD)
            .ok_or_else(|| format!("a record of {} is too long", self.records_path.display()))?;
        self.records
            .write_all(record)
            .map_err(|error| format!("cannot write {}: {error}", self.records_path.display()))?;
        let offset = self.end;
        self.end = offset
            .checked_add(u64::from(length))
            .ok_or_else(|| format!("{} is too long", self.records_path.display()))?;
        Ok(RecordPlace { offset, length })
    }

    /// Writes out what is left of both files.
    pub(crate) fn finish(mut self) -> Result<(), String> {
        self.records
            .flush()
            .and_then(|()| self.places.flush())
            .map_err(|error| format!("cannot write {}: {error}", self.records_path.display()))
    }
}

impl std::fmt::Debug for PoolReader {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PoolReader")
            .field("records", &self.records_path)
            .finish_non_exhaustive()
    }
}

/// A pool being read: both files are read once into memory and each value is decoded on demand the
/// first time a number names it.
pub(crate) struct PoolReader {
    records: Vec<u8>,
    places: Vec<u8>,
    records_path: PathBuf,
    decoded: RefCell<Vec<Option<Value>>>,
}

impl PoolReader {
    pub(crate) fn open(records: &Path, places: &Path) -> Result<Self, String> {
        let read_all = |path: &Path| {
            std::fs::read(path).map_err(|error| format!("cannot read {}: {error}", path.display()))
        };
        let records_bytes = read_all(records)?;
        let places_bytes = read_all(places)?;
        let count = places_bytes.len().checked_div(PLACE_WIDTH).unwrap_or(0);
        Ok(Self {
            records: records_bytes,
            places: places_bytes,
            records_path: records.to_path_buf(),
            decoded: RefCell::new(vec![None; count]),
        })
    }

    /// The value pooled as `number`.
    pub(super) fn value(reader: &Rc<Self>, number: u32) -> Result<Value, String> {
        let at = usize::try_from(number).map_err(|error| {
            format!(
                "the pool of {} holds no value {number}: {error}",
                reader.records_path.display()
            )
        })?;
        if let Some(value) = reader.decoded.borrow().get(at).and_then(Option::as_ref) {
            return Ok(value.clone());
        }
        let place = reader.place(number)?;
        let bytes = reader.record(place)?;
        // What the entry holds is read from the pool as it is met, with nothing borrowed here.
        let value = reading_pooled(reader, || {
            crate::wire::from_slice::<EntryRead>(bytes).map(EntryRead::value)
        })
        .map_err(|error| format!("cannot read {}: {error}", reader.records_path.display()))?;
        if let Some(slot) = reader.decoded.borrow_mut().get_mut(at) {
            *slot = Some(value.clone());
        }
        Ok(value)
    }

    /// How many values have been decoded.
    #[cfg(test)]
    pub(super) fn decoded_count(&self) -> usize {
        self.decoded
            .borrow()
            .iter()
            .filter(|entry| entry.is_some())
            .count()
    }

    /// Where the entry of `number` is.
    fn place(&self, number: u32) -> Result<RecordPlace, String> {
        let start = usize::try_from(number)
            .ok()
            .and_then(|index| index.checked_mul(PLACE_WIDTH));
        let end = start.and_then(|start| start.checked_add(PLACE_WIDTH));
        let written = start
            .zip(end)
            .and_then(|(start, end)| self.places.get(start..end))
            .ok_or_else(|| {
                format!(
                    "the pool of {} holds no value {number}",
                    self.records_path.display()
                )
            })?;
        let (offset, length) = written.split_at(8);
        let offset = <[u8; 8]>::try_from(offset).map(u64::from_le_bytes);
        let length = <[u8; 4]>::try_from(length).map(u32::from_le_bytes);
        offset
            .ok()
            .zip(length.ok())
            .map(|(offset, length)| RecordPlace { offset, length })
            .ok_or_else(|| format!("the pool of {} is malformed", self.records_path.display()))
    }

    /// The bytes of the record at `place`.
    pub(crate) fn record(&self, place: RecordPlace) -> Result<&[u8], String> {
        if place.length > LONGEST_RECORD {
            return Err(format!(
                "a record of {} is too long",
                self.records_path.display()
            ));
        }
        let start = usize::try_from(place.offset)
            .map_err(|error| format!("cannot read {}: {error}", self.records_path.display()))?;
        let length = usize::try_from(place.length).map_err(|error| {
            format!(
                "a record of {} is too long: {error}",
                self.records_path.display()
            )
        })?;
        let end = start
            .checked_add(length)
            .ok_or_else(|| format!("cannot read {}", self.records_path.display()))?;
        self.records
            .get(start..end)
            .ok_or_else(|| format!("cannot read {}", self.records_path.display()))
    }

    /// The record at `place`, read with the values it names taken from the pool.
    pub(crate) fn read<Record: for<'de> Deserialize<'de>>(
        reader: &Rc<Self>,
        place: RecordPlace,
    ) -> Result<Record, String> {
        let bytes = reader.record(place)?;
        reading_pooled(reader, || crate::wire::from_slice::<Record>(bytes))
            .map_err(|error| format!("cannot read {}: {error}", reader.records_path.display()))
    }
}
