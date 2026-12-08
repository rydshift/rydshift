use std::rc::Rc;

use super::{Pool, PoolReader, pooled, reading_pooled, record};
use crate::types::{IntType, Ty, Type, Tys};

fn directory(name: &str) -> Result<std::path::PathBuf, String> {
    let directory =
        std::env::temp_dir().join(format!("rydshift-pool-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    Ok(directory)
}

fn pair() -> Type {
    Type::Tuple(Tys::new(vec![
        Type::Int(IntType::U16),
        Type::Slice(Ty::new(Type::Char)),
    ]))
}

/// Writes each of `values` as a record of a pool in `directory`, and gives where each is and the
/// text of each.
fn written(
    directory: &std::path::Path,
    values: &[Type],
) -> Result<Vec<(super::RecordPlace, String)>, String> {
    let pool = Pool::create(&directory.join("records"), &directory.join("places"))?;
    let (places, pool) = pooled(pool, || {
        values
            .iter()
            .map(|value| {
                let text = serde_json::to_string(value).map_err(|error| error.to_string())?;
                Ok((record(text.as_bytes())?, text))
            })
            .collect::<Result<Vec<_>, String>>()
    });
    pool.ok_or("the pool was lost")?.finish()?;
    places
}

#[test]
fn a_type_pooled_is_read_back_where_its_record_is_read() -> Result<(), String> {
    let directory = directory("read")?;
    let values = [
        pair(),
        Type::Reference {
            mutable: true,
            pointee: Ty::new(pair()),
        },
    ];
    let places = written(&directory, &values)?;
    // The values a record holds are numbers, and what they number is in the pool once.
    let texts: Vec<&str> = places.iter().map(|(_, text)| text.as_str()).collect();
    assert!(texts.iter().all(|text| !text.contains("Char")), "{texts:?}");
    let reader = Rc::new(PoolReader::open(
        &directory.join("records"),
        &directory.join("places"),
    )?);
    let read = places
        .iter()
        .map(|(place, _)| PoolReader::read::<Type>(&reader, *place))
        .collect::<Result<Vec<_>, String>>();
    std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
    assert_eq!(read?, values);
    Ok(())
}

#[test]
fn a_value_is_decoded_only_where_it_is_named() -> Result<(), String> {
    let directory = directory("lazy")?;
    let places = written(&directory, &[pair(), Type::Bool])?;
    let reader = Rc::new(PoolReader::open(
        &directory.join("records"),
        &directory.join("places"),
    )?);
    let second = places.get(1).ok_or("two records were written")?.0;
    let read = PoolReader::read::<Type>(&reader, second);
    let decoded = reader.decoded_count();
    std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
    assert_eq!(read?, Type::Bool);
    // `Bool` holds no pooled value; the tuple's parts were never named.
    assert_eq!(decoded, 0);
    Ok(())
}

#[test]
fn a_number_read_twice_is_one_value() -> Result<(), String> {
    let directory = directory("twice")?;
    let places = written(&directory, &[pair(), pair()])?;
    let reader = Rc::new(PoolReader::open(
        &directory.join("records"),
        &directory.join("places"),
    )?);
    let read = places
        .iter()
        .map(|(place, _)| PoolReader::read::<Type>(&reader, *place))
        .collect::<Result<Vec<_>, String>>();
    std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
    let read = read?;
    let parts = |ty: Option<&Type>| match ty {
        Some(Type::Tuple(parts)) => Some(parts.place()),
        Some(_) | None => None,
    };
    assert_eq!(parts(read.first()), parts(read.get(1)));
    assert!(parts(read.first()).is_some());
    Ok(())
}

#[test]
fn a_number_the_pool_does_not_hold_is_an_error() -> Result<(), String> {
    let directory = directory("missing")?;
    written(&directory, &[])?;
    let reader = Rc::new(PoolReader::open(
        &directory.join("records"),
        &directory.join("places"),
    )?);
    let read = reading_pooled(&reader, || {
        serde_json::from_str::<Type>(r#"{"Tuple":{"Seen":0}}"#)
    });
    std::fs::remove_dir_all(&directory).map_err(|error| error.to_string())?;
    assert!(read.is_err());
    // Nor is a number read where no values are shared.
    assert!(serde_json::from_str::<Type>(r#"{"Tuple":{"Seen":0}}"#).is_err());
    Ok(())
}
