//! A library as it is kept: a file a crate that links it reads first, its items and the values
//! they share as records beside it, read where they are named (`store.rs`), and its functions'
//! bodies in a file of their own, which only the generation of the crate itself reads. The items
//! share their proofs and types through the pool (`crate::shared::pooled`); the bodies share
//! theirs within their own file, so what one holds never names a value the other wrote.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, ErrorKind, Write};
use std::path::{Path, PathBuf};
use std::rc::Rc;

use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::header::{ExtrasRef, Header, StoredHeader};
use super::{ItemEntry, Library, LibraryRef, LinkedItems, ModuleEntry, file_name};
use crate::Module;
use crate::adt::Representation;
use crate::backend::Items;
use crate::body::Body;
use crate::call::Proof;
use crate::island::home::Island;
use crate::island::reaching::island_symbols;
use crate::item::{Code, Item, Param};
use crate::shared::{self, Pool, PoolReader, RecordPlace, pooled, reading_pooled, sharing};
use crate::symbol::{CrateKey, SymbolId};

thread_local! {
    /// Where the bodies of the library being written go.
    static WRITING: RefCell<Option<BodyWriter>> = const { RefCell::new(None) };
    /// The bodies of the crate being read with them, read first, each until its function takes
    /// it. None where a library is read as its declarations.
    static READING: RefCell<Option<Vec<Option<Box<Body>>>>> = const { RefCell::new(None) };
}

/// The file beside `file_name`'s that the crate `key`'s bodies are kept in.
pub fn bodies_file_name(key: CrateKey) -> String {
    format!("lib-{:016x}.bodies.bin", key.0)
}

/// The file of the records of the crate `key`'s items and of the values they share.
fn records_file_name(key: CrateKey) -> String {
    format!("lib-{:016x}.records", key.0)
}

/// The file of where each value of the crate `key`'s pool is among its records.
fn places_file_name(key: CrateKey) -> String {
    format!("lib-{:016x}.places", key.0)
}

/// The bodies of a crate written as length-prefixed self-contained binary frames, so unreached
/// bodies can be skipped in O(1) without decoding.
pub struct BodyWriter {
    out: BufWriter<File>,
    path: PathBuf,
    count: u32,
}

impl BodyWriter {
    /// A writer of the bodies of the crate `key`, kept in `directory`, none written yet.
    pub fn create(directory: &Path, key: CrateKey) -> Result<Self, String> {
        std::fs::create_dir_all(directory)
            .map_err(|error| format!("cannot write {}: {error}", directory.display()))?;
        let path = directory.join(bodies_file_name(key));
        let file = File::create(&path)
            .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
        Ok(Self {
            out: BufWriter::new(file),
            path,
            count: 0,
        })
    }

    /// Writes `body` as the next length-prefixed binary frame, and gives the index it is at.
    pub fn write(&mut self, body: &Body) -> Result<u32, String> {
        let index = self.count;
        let out = &mut self.out;
        shared::with_scratch(|bytes| {
            sharing(|| crate::wire::to_buf(body, bytes)).map_err(|error| error.to_string())?;
            let length = u32::try_from(bytes.len())
                .map_err(|error| format!("a body frame exceeds u32::MAX bytes: {error}"))?;
            out.write_all(&length.to_le_bytes())
                .and_then(|()| out.write_all(bytes))
                .map_err(|error| error.to_string())
        })
        .map_err(|error| format!("cannot write {}: {error}", self.path.display()))?;
        self.count = index
            .checked_add(1)
            .ok_or("more bodies than can be numbered")?;
        Ok(index)
    }

    /// Flushes all written body frames.
    pub fn finish(mut self) -> Result<(), String> {
        self.out
            .flush()
            .map_err(|error| format!("cannot write {}: {error}", self.path.display()))
    }
}

/// Keeps `library`, the crate `key`, in `directory`: what a crate that links it reads first in
/// the file `file_name` names, its items and the values they share as records beside it, and its
/// bodies in the file `bodies_file_name` names, which `bodies` has written those of so far that
/// its session wrote out, where it did.
pub fn write_library(
    directory: &Path,
    key: CrateKey,
    library: &LibraryRef<'_>,
    bodies: Option<BodyWriter>,
) -> Result<(), String> {
    let path = directory.join(file_name(key));
    let bodies = match bodies {
        Some(bodies) => bodies,
        None => BodyWriter::create(directory, key)?,
    };
    let pool = Pool::create(
        &directory.join(records_file_name(key)),
        &directory.join(places_file_name(key)),
    )?;
    let outer = WRITING.replace(Some(bodies));
    let (written, pool) = pooled(pool, || write_header(&path, library));
    let bodies = WRITING.replace(outer);
    written?;
    pool.ok_or_else(|| "the pool stopped being written while the library was".to_string())?
        .finish()?;
    bodies
        .ok_or_else(|| "the bodies stopped being written while the library was".to_string())?
        .finish()
}

/// Writes the records of `library`'s items, then its file at `path`.
fn write_header(path: &Path, library: &LibraryRef<'_>) -> Result<(), String> {
    let mut modules = Vec::with_capacity(library.modules.len());
    for module in library.modules {
        let mut items = Vec::with_capacity(module.items.len());
        for item in &module.items {
            items.push(ItemEntry {
                symbols: item.declared_symbols(),
                place: written_record(item)?,
            });
        }
        modules.push(ModuleEntry {
            id: module.id,
            path: module.path.clone(),
            items,
            computed: written_record(&module.computed)?,
            reexports: module.reexports.clone(),
        });
    }
    let mut extras: BTreeMap<SymbolId, ExtrasRef<'_>> = BTreeMap::new();
    for (symbol, needs) in library.needs {
        extras.entry(*symbol).or_default().needs = needs;
    }
    for (symbol, requirements) in library.requirements {
        extras.entry(*symbol).or_default().requirements = requirements;
    }
    for (symbol, codec_needs) in library.codec_needs {
        extras.entry(*symbol).or_default().codec_needs = codec_needs;
    }
    let extras = extras
        .into_iter()
        .map(|(symbol, extras)| Ok((symbol, written_record(&extras)?)))
        .collect::<Result<Vec<_>, String>>()?;
    let items = || library.modules.iter().flat_map(|module| &module.items);
    let header = Header {
        library,
        modules,
        extras,
        island_symbols: island_symbols(items()),
        island: library.island.map(written_record).transpose()?,
        opaque: items()
            .filter_map(|item| match item {
                Item::Adt(adt) if matches!(adt.representation, Representation::Opaque(_)) => {
                    Some(adt.symbol)
                }
                Item::Adt(_)
                | Item::TypeAlias(_)
                | Item::Constant(_)
                | Item::Function(_)
                | Item::Trait(_)
                | Item::Impl(_) => None,
            })
            .collect(),
    };
    shared::with_scratch(|bytes| {
        crate::wire::to_buf(&header, bytes).map_err(|error| error.to_string())?;
        std::fs::write(path, bytes).map_err(|error| error.to_string())
    })
    .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Writes `value` as the next record of the library being written, and gives where it is.
fn written_record(value: &impl Serialize) -> Result<RecordPlace, String> {
    shared::with_scratch(|bytes| {
        crate::wire::to_buf(value, bytes).map_err(|error| error.to_string())?;
        shared::record(bytes)
    })
}

/// The library `key` as a crate that links it reads it, when it was kept in `directory`: its
/// items are read where they are named (`LinkedItems`).
pub fn read_library(directory: &Path, key: CrateKey) -> Result<Option<Library>, String> {
    let path = directory.join(file_name(key));
    let bytes = match std::fs::read(&path) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    let reader = Rc::new(PoolReader::open(
        &directory.join(records_file_name(key)),
        &directory.join(places_file_name(key)),
    )?);
    let stored: StoredHeader = reading_pooled(&reader, || crate::wire::from_slice(&bytes))
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    Ok(Some(stored.into_library(reader)))
}

/// The crate `key` as declarations with `Code::Declared { held: Some(index) }` references to its
/// bodies file, without reading the bodies into memory.
pub fn read_crate_declarations(
    directory: &Path,
    key: CrateKey,
) -> Result<Option<(Library, Vec<Module>)>, String> {
    let Some(mut library) = read_library(directory, key)? else {
        return Ok(None);
    };
    let pool = library
        .pool
        .clone()
        .ok_or_else(|| "a library was read without its pool".to_string())?;
    let items = LinkedItems::new(pool, std::mem::take(&mut library.modules), Vec::new());
    let modules = items.into_modules()?;
    Ok(Some((library, modules)))
}

/// The crate `key` as its own generation reads it, when it was kept in `directory`: the library,
/// and its modules with their functions' bodies.
pub fn read_crate(
    directory: &Path,
    key: CrateKey,
) -> Result<Option<(Library, Vec<Module>)>, String> {
    let Some(mut library) = read_library(directory, key)? else {
        return Ok(None);
    };
    let pool = library
        .pool
        .clone()
        .ok_or_else(|| "a library was read without its pool".to_string())?;
    let items = LinkedItems::new(pool, std::mem::take(&mut library.modules), Vec::new());
    let outer = READING.replace(Some(read_bodies(directory, key)?));
    let modules = items.into_modules();
    READING.replace(outer);
    Ok(Some((library, modules?)))
}

/// Gives each function of `modules`, the crate `key`'s, that its session wrote the body of out
/// the body again, from the crate's bodies kept in `directory`.
pub fn restore_bodies(
    directory: &Path,
    key: CrateKey,
    modules: &mut [Module],
) -> Result<(), String> {
    restore_bodies_for(directory, key, modules, &Items::All)
}

/// Restores held function bodies only for items included in `items`, skipping unreached frames in
/// O(1) without decoding them.
pub fn restore_bodies_for(
    directory: &Path,
    key: CrateKey,
    modules: &mut [Module],
    items: &Items,
) -> Result<(), String> {
    let path = directory.join(bodies_file_name(key));
    let bytes =
        std::fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let frames = split_body_frames(&bytes, &path)?;
    let mut failure: Option<String> = None;
    for module in modules.iter_mut() {
        for item in &mut module.items {
            if !items.includes(item.symbol()) {
                continue;
            }
            item.functions_mut(&mut |function| {
                if failure.is_some() {
                    return;
                }
                let Code::Declared {
                    held: Some(index), ..
                } = function.code
                else {
                    return;
                };
                let Some(frame) = usize::try_from(index).ok().and_then(|at| frames.get(at)) else {
                    failure = Some(format!(
                        "the bodies of the crate hold no body {index} among them"
                    ));
                    return;
                };
                let body = match sharing(|| crate::wire::from_slice::<Box<Body>>(frame)) {
                    Ok(body) => body,
                    Err(error) => {
                        failure = Some(format!("cannot read {}: {error}", path.display()));
                        return;
                    }
                };
                if let Code::Declared { params, .. } = std::mem::replace(
                    &mut function.code,
                    Code::Declared {
                        params: Vec::new(),
                        erased: Vec::new(),
                        held: None,
                    },
                ) {
                    function.code = Code::Body { params, body };
                }
            });
        }
    }
    match failure {
        Some(message) => Err(message),
        None => Ok(()),
    }
}

fn split_body_frames<'a>(bytes: &'a [u8], path: &Path) -> Result<Vec<&'a [u8]>, String> {
    let mut frames = Vec::new();
    let mut rest = bytes;
    while !rest.is_empty() {
        let Some((len_bytes, tail)) = rest.split_at_checked(4) else {
            return Err(format!(
                "cannot read {}: truncated frame length",
                path.display()
            ));
        };
        let len_arr = <[u8; 4]>::try_from(len_bytes).map_err(|error| {
            format!(
                "cannot read {}: malformed frame length: {error}",
                path.display()
            )
        })?;
        let length = usize::try_from(u32::from_le_bytes(len_arr)).map_err(|error| {
            format!(
                "cannot read {}: frame length exceeds usize: {error}",
                path.display()
            )
        })?;
        let Some((frame, after)) = tail.split_at_checked(length) else {
            return Err(format!(
                "cannot read {}: truncated body frame",
                path.display()
            ));
        };
        frames.push(frame);
        rest = after;
    }
    Ok(frames)
}

fn read_bodies(directory: &Path, key: CrateKey) -> Result<Vec<Option<Box<Body>>>, String> {
    let path = directory.join(bodies_file_name(key));
    let bytes =
        std::fs::read(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let frames = split_body_frames(&bytes, &path)?;
    frames
        .into_iter()
        .map(|frame| {
            sharing(|| crate::wire::from_slice::<Box<Body>>(frame))
                .map(Some)
                .map_err(|error| format!("cannot read {}: {error}", path.display()))
        })
        .collect()
}

/// `Code` as written: a body is written among the library's bodies where a library is written,
/// and the function as its declaration with where the body is.
#[derive(Serialize)]
enum Written<'code> {
    Body {
        params: &'code [Param],
        body: &'code Body,
    },
    Island(&'code Island),
    Declared {
        params: &'code [Param],
        erased: &'code [Proof],
        held: Option<u32>,
    },
}

#[derive(Deserialize)]
enum Read {
    Body {
        params: Vec<Param>,
        body: Box<Body>,
    },
    Island(Island),
    Declared {
        params: Vec<Param>,
        erased: Vec<Proof>,
        held: Option<u32>,
    },
}

impl Serialize for Code {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Code::Body { params, body } => match held(body) {
                Some(Ok(index)) => Written::Declared {
                    params,
                    erased: &body.erased,
                    held: Some(index),
                }
                .serialize(serializer),
                Some(Err(message)) => Err(S::Error::custom(message)),
                None => Written::Body { params, body }.serialize(serializer),
            },
            Code::Island(island) => Written::Island(island).serialize(serializer),
            Code::Declared {
                params,
                erased,
                held,
            } => Written::Declared {
                params,
                erased,
                held: *held,
            }
            .serialize(serializer),
        }
    }
}

/// Writes `body` among the bodies of the library being written, where one is, and gives the
/// index it is at.
fn held(body: &Body) -> Option<Result<u32, String>> {
    let mut bodies = WRITING.take()?;
    let index = bodies.write(body);
    WRITING.replace(Some(bodies));
    Some(index)
}

impl<'de> Deserialize<'de> for Code {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(match Read::deserialize(deserializer)? {
            Read::Body { params, body } => Code::Body { params, body },
            Read::Island(island) => Code::Island(island),
            Read::Declared {
                params,
                erased,
                held: None,
            } => Code::Declared {
                params,
                erased,
                held: None,
            },
            Read::Declared {
                params,
                erased,
                held: Some(index),
            } => match taken(index) {
                Taken::Body(body) => Code::Body { params, body },
                Taken::Declared => Code::Declared {
                    params,
                    erased,
                    held: Some(index),
                },
                Taken::Missing => {
                    return Err(D::Error::custom(format!(
                        "the library holds no body {index} among its bodies"
                    )));
                }
            },
        })
    }
}

enum Taken {
    Body(Box<Body>),
    Declared,
    Missing,
}

/// The body at `index` of the library being read with its bodies, or that it is read as its
/// declarations.
fn taken(index: u32) -> Taken {
    READING.with_borrow_mut(|reading| match reading {
        None => Taken::Declared,
        Some(bodies) => usize::try_from(index)
            .ok()
            .and_then(|index| bodies.get_mut(index))
            .and_then(Option::take)
            .map_or(Taken::Missing, Taken::Body),
    })
}

#[cfg(test)]
mod tests;
