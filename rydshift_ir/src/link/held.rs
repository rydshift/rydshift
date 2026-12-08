//! A library's bodies, kept in a file of their own: a crate that links the library reads its
//! declarations alone, and only the generation of the crate itself reads its bodies as well. Each
//! file shares its proofs within itself (`call::proofs::sharing`), so what one holds never names a
//! proof the other wrote.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufReader, BufWriter, ErrorKind, Write};
use std::path::Path;

use serde::de::Error as _;
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::{Library, LibraryRef, file_name};
use crate::body::Body;
use crate::call::Proof;
use crate::call::proofs::{sharing, writing_within};
use crate::island::home::Island;
use crate::item::{Code, Param};
use crate::symbol::CrateKey;

thread_local! {
    /// Where the bodies of the library being written go.
    static WRITING: RefCell<Option<Bodies>> = const { RefCell::new(None) };
    /// The bodies of the library being read with them, read first, each until its function
    /// takes it. None where the library is read as its declarations.
    static READING: RefCell<Option<Vec<Option<Box<Body>>>>> = const { RefCell::new(None) };
}

/// What a session reads of a library.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Holding {
    /// Its functions' bodies, which only the generation of the crate itself translates.
    Bodies,
    /// Its declarations, which a crate that links it reaches it by.
    Declarations,
}

/// The file beside `file_name`'s that the crate `key`'s bodies are kept in.
pub fn bodies_file_name(key: CrateKey) -> String {
    format!("lib-{:016x}.bodies.json", key.0)
}

/// The bodies written so far, a JSON array as it is written.
struct Bodies {
    out: BufWriter<File>,
    count: u32,
    /// The number each proof written among the bodies was written as.
    written: HashMap<usize, u32>,
}

impl Bodies {
    /// Writes `body` as the next of the bodies, and gives the index it is at.
    fn write(&mut self, body: &Body) -> Result<u32, String> {
        let index = self.count;
        let separator: &[u8] = if index == 0 { b"[" } else { b"," };
        let Self { out, written, .. } = self;
        out.write_all(separator)
            .map_err(|error| error.to_string())
            .and_then(|()| {
                writing_within(written, || serde_json::to_writer(&mut *out, body))
                    .map_err(|error| error.to_string())
            })?;
        self.count = index
            .checked_add(1)
            .ok_or("more bodies than can be numbered")?;
        Ok(index)
    }

    /// Closes the array and writes out what is left of it.
    fn finish(mut self) -> std::io::Result<()> {
        let end: &[u8] = if self.count == 0 { b"[]" } else { b"]" };
        self.out.write_all(end)?;
        self.out.flush()
    }
}

/// Keeps `library`, the crate `key`, in `directory`: its declarations in the file `file_name`
/// names, its bodies in the one `bodies_file_name` names.
pub fn write_library(
    directory: &Path,
    key: CrateKey,
    library: &LibraryRef<'_>,
) -> Result<(), String> {
    let path = directory.join(file_name(key));
    let bodies_path = directory.join(bodies_file_name(key));
    let created = |path: &Path| {
        File::create(path).map_err(|error| format!("cannot write {}: {error}", path.display()))
    };
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("cannot write {}: {error}", directory.display()))?;
    let bodies = Bodies {
        out: BufWriter::new(created(&bodies_path)?),
        count: 0,
        written: HashMap::new(),
    };
    let declarations = created(&path)?;
    let outer = WRITING.replace(Some(bodies));
    let written = sharing(|| {
        let mut out = BufWriter::new(declarations);
        serde_json::to_writer(&mut out, library)
            .map_err(|error| error.to_string())
            .and_then(|()| out.flush().map_err(|error| error.to_string()))
    });
    let bodies = WRITING.replace(outer);
    written.map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    bodies
        .ok_or_else(|| "the bodies stopped being written while the library was".to_string())?
        .finish()
        .map_err(|error| format!("cannot write {}: {error}", bodies_path.display()))
}

/// The crate `key`, when it was kept in `directory`, with as much of it as `holding` says.
pub fn read_library(
    directory: &Path,
    key: CrateKey,
    holding: Holding,
) -> Result<Option<Library>, String> {
    let path = directory.join(file_name(key));
    let file = match File::open(&path) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    let bodies = match holding {
        Holding::Bodies => Some(read_bodies(directory, key)?),
        Holding::Declarations => None,
    };
    let outer = READING.replace(bodies);
    let read = sharing(|| crate::json::from_reader(BufReader::new(file)));
    READING.replace(outer);
    read.map(Some)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

fn read_bodies(directory: &Path, key: CrateKey) -> Result<Vec<Option<Box<Body>>>, String> {
    let path = directory.join(bodies_file_name(key));
    let file =
        File::open(&path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    sharing(|| crate::json::from_reader::<Vec<Box<Body>>>(BufReader::new(file)))
        .map(|bodies| bodies.into_iter().map(Some).collect())
        .map_err(|error| format!("cannot read {}: {error}", path.display()))
}

/// `Code` as written: a body is held among the library's bodies where a library is written.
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
    },
    Held {
        params: &'code [Param],
        erased: &'code [Proof],
        index: u32,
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
    },
    Held {
        params: Vec<Param>,
        erased: Vec<Proof>,
        index: u32,
    },
}

impl Serialize for Code {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Code::Body { params, body } => match held(body) {
                Some(Ok(index)) => Written::Held {
                    params,
                    erased: &body.erased,
                    index,
                }
                .serialize(serializer),
                Some(Err(message)) => Err(S::Error::custom(message)),
                None => Written::Body { params, body }.serialize(serializer),
            },
            Code::Island(island) => Written::Island(island).serialize(serializer),
            Code::Declared { params, erased } => {
                Written::Declared { params, erased }.serialize(serializer)
            }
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
            Read::Declared { params, erased } => Code::Declared { params, erased },
            Read::Held {
                params,
                erased,
                index,
            } => match taken(index) {
                Taken::Body(body) => Code::Body { params, body },
                Taken::Declared => Code::Declared { params, erased },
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
