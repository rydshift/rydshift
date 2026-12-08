use std::fs::File;
use std::io::BufWriter;

use super::{Bodies, READING, WRITING, read_bodies};
use crate::body::Body;
use crate::item::{Code, Param};
use crate::symbol::{CrateKey, LocalId, SpanId};
use crate::types::Type;

fn span() -> SpanId {
    SpanId {
        krate: CrateKey(7),
        index: 3,
    }
}

fn code() -> Code {
    Code::Body {
        params: vec![Param {
            local: LocalId(0),
            ty: Type::Bool,
            span: span(),
            pattern: None,
        }],
        body: Box::new(Body::empty(span())),
    }
}

/// `code` written as a library writes it, and the bodies it wrote beside it.
fn written(directory: &std::path::Path) -> Result<String, String> {
    let key = CrateKey(7);
    let file = File::create(directory.join(super::bodies_file_name(key)))
        .map_err(|error| error.to_string())?;
    WRITING.replace(Some(Bodies {
        out: BufWriter::new(file),
        count: 0,
        written: crate::shared::Written::default(),
    }));
    let json = serde_json::to_string(&code()).map_err(|error| error.to_string());
    let bodies = WRITING.take().ok_or("the bodies stopped being written")?;
    bodies.finish().map_err(|error| error.to_string())?;
    json
}

fn directory(name: &str) -> Result<std::path::PathBuf, String> {
    let directory =
        std::env::temp_dir().join(format!("rydshift-held-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    Ok(directory)
}

#[test]
fn a_body_written_outside_a_library_is_written_whole() -> Result<(), String> {
    let json = serde_json::to_string(&code()).map_err(|error| error.to_string())?;
    assert!(json.starts_with(r#"{"Body":"#), "{json}");
    let read: Code = serde_json::from_str(&json).map_err(|error| error.to_string())?;
    assert!(matches!(read, Code::Body { .. }));
    Ok(())
}

#[test]
fn a_library_read_with_its_bodies_holds_them_and_one_read_as_declarations_does_not()
-> Result<(), String> {
    let directory = directory("both")?;
    let json = written(&directory)?;
    assert!(json.starts_with(r#"{"Held":"#), "{json}");
    let read: Code = serde_json::from_str(&json).map_err(|error| error.to_string())?;
    let Code::Declared { params, erased } = read else {
        return Err(format!("read as its declaration: {read:?}"));
    };
    assert_eq!(params.len(), 1);
    assert!(erased.is_empty());
    READING.replace(Some(read_bodies(&directory, CrateKey(7))?));
    let read = serde_json::from_str::<Code>(&json).map_err(|error| error.to_string());
    READING.replace(None);
    std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
    assert!(matches!(read?, Code::Body { .. }));
    Ok(())
}

#[test]
fn a_body_the_bodies_do_not_hold_is_an_error() -> Result<(), String> {
    let directory = directory("missing")?;
    let json = written(&directory)?;
    READING.replace(Some(Vec::new()));
    let read = serde_json::from_str::<Code>(&json);
    READING.replace(None);
    std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
    let Err(error) = read else {
        return Err("a body the library does not hold was read".to_string());
    };
    assert!(error.to_string().contains("holds no body 0"), "{error}");
    Ok(())
}
