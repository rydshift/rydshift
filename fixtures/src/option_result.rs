use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};
use std::pin::Pin;

struct Wrapped(i32);

impl Deref for Wrapped {
    type Target = i32;

    fn deref(&self) -> &i32 {
        &self.0
    }
}

impl DerefMut for Wrapped {
    fn deref_mut(&mut self) -> &mut i32 {
        &mut self.0
    }
}

fn bump_dereferenced<T: DerefMut<Target = i32>>(value: &mut Option<T>) {
    if let Some(inner) = value.as_deref_mut() {
        *inner += 1;
    }
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

pub fn option_pipeline(value: Option<i32>) -> Option<i32> {
    value
        .map(|number| number + 1)
        .and_then(|number| {
            if number % 2 == 0 {
                Some(number * 2)
            } else {
                None
            }
        })
        .or_else(|| std::hint::black_box(Some(99)))
}
pub fn result_pipeline(value: Result<i32, &str>) -> Result<i32, String> {
    value
        .map(|number| number + 1)
        .map_err(|error| format!("error:{error}"))
        .and_then(|number| {
            if number > 0 {
                Ok(number * 2)
            } else {
                Err("nonpositive".to_string())
            }
        })
}
pub fn panic_case_unwrap_none() {
    let value: Option<i32> = std::hint::black_box(None);
    println!("{}", value.unwrap());
}
pub fn panic_case_unwrap_err() {
    let value: Result<i32, &str> = std::hint::black_box(Err("boom"));
    println!("{}", value.unwrap());
}

pub fn main() {
    for value in [None, Some(1), Some(2)] {
        println!("option_pipeline({value:?}) = {:?}", option_pipeline(value));
    }
    println!("filter true = {:?}", Some(4).filter(|number| *number > 2));
    println!("filter false = {:?}", Some(1).filter(|number| *number > 2));
    println!(
        "unwrap_or = {:?}",
        std::hint::black_box(None::<i32>).unwrap_or(7)
    );
    println!(
        "unwrap_or_else = {:?}",
        std::hint::black_box(None::<i32>).unwrap_or_else(|| std::hint::black_box(8))
    );
    println!(
        "default i32 = {:?}",
        std::hint::black_box(None::<i32>).unwrap_or_default()
    );
    println!(
        "default string = {:?}",
        std::hint::black_box(None::<String>).unwrap_or_default()
    );
    println!(
        "default vec = {:?}",
        std::hint::black_box(None::<Vec<i32>>).unwrap_or_default()
    );
    println!("ok_or some = {:?}", Some(2).ok_or("missing"));
    println!(
        "ok_or none = {:?}",
        None::<i32>.ok_or_else(|| "missing".to_string())
    );
    let mut slot = Some(3);
    println!("take = {:?}", slot.take());
    println!("after take = {:?}", slot);
    println!("replace = {:?}", slot.replace(5));
    println!("after replace = {:?}", slot);
    println!("as_ref = {:?}", slot.as_ref().map(|number| *number + 1));
    if let Some(number) = slot.as_mut() {
        *number += 2;
    }
    println!("as_mut = {:?}", slot);
    let inserted = slot.get_or_insert_with(|| std::hint::black_box(10));
    *inserted += 1;
    println!("get_or_insert_with = {:?}", slot);
    println!("zip = {:?}", Some(1).zip(Some("a")));
    println!(
        "zip none = {:?}",
        Some(1).zip(std::hint::black_box(None::<&str>))
    );
    println!("xor left = {:?}", Some(1).xor(None));
    println!("xor both = {:?}", Some(1).xor(Some(2)));
    println!("flatten some = {:?}", Some(Some(3)).flatten());
    println!("flatten inner none = {:?}", Some(None::<i32>).flatten());
    println!("flatten none = {:?}", None::<Option<i32>>.flatten());
    println!(
        "is_some_and = {:?}",
        Some(4).is_some_and(|number| number > 3)
    );
    println!("map_or = {:?}", Some(2).map_or(9, |number| number * 2));
    println!(
        "map_or none = {:?}",
        None::<i32>.map_or_else(|| 9, |number| number * 2)
    );
    println!("nested some none = {:?}", Some(None::<i32>));
    println!("nested none = {:?}", None::<Option<i32>>);
    println!("option unit some = {:?}", Some(()));
    println!("option unit none = {:?}", None::<()>);
    println!("result ok() = {:?}", Ok::<i32, &str>(3).ok());
    println!("result err() = {:?}", Err::<i32, &str>("bad").err());
    println!(
        "result order = {:?} {:?}",
        Ok::<i32, i32>(2).partial_cmp(&Err(0)),
        Ord::cmp(&Err::<i32, i32>(4), &Err(3))
    );
    let single = (5u32,);
    println!(
        "tuple one = {:?} {:?} {}",
        single.partial_cmp(&(6,)),
        Ord::cmp(&single, &(4,)),
        hashed(&single)
    );
    for value in [Ok(2), Ok(-2), Err("bad")] {
        println!("result_pipeline({value:?}) = {:?}", result_pipeline(value));
    }
    println!(
        "result unwrap_or ok = {:?}",
        std::hint::black_box(Ok::<i32, &str>(4)).unwrap_or(8)
    );
    println!(
        "result unwrap_or err = {:?}",
        std::hint::black_box(Err::<i32, &str>("bad")).unwrap_or(8)
    );
    println!(
        "result or_else = {:?}",
        Err::<i32, &str>("bad").or_else(|error| Ok::<i32, &str>(error.len() as i32))
    );
    for source in ["12", "bad", "-3"] {
        println!(
            "parse fallback {source:?} = {:?}",
            source.parse::<i32>().unwrap_or(-1)
        );
    }
    println!(
        "nested debug = {:?}",
        Ok::<Option<Result<i32, &str>>, &str>(Some(Err("inner")))
    );
    println!(
        "collect option ok = {:?}",
        [Some(1), Some(2)].into_iter().collect::<Option<Vec<_>>>()
    );
    println!(
        "collect option none = {:?}",
        [Some(1), None].into_iter().collect::<Option<Vec<_>>>()
    );
    println!(
        "collect result ok = {:?}",
        [Ok::<i32, &str>(1), Ok(2)]
            .into_iter()
            .collect::<Result<Vec<_>, _>>()
    );
    println!(
        "collect result err = {:?}",
        [Ok(1), Err("bad")]
            .into_iter()
            .collect::<Result<Vec<i32>, _>>()
    );
    println!("option ordering = {:?}", None < Some(0));
    println!("option comparison = {:?}", Some(2) > Some(1));
    let mut wrapped = Some(Wrapped(4));
    if let Some(inner) = wrapped.as_deref_mut() {
        *inner += 2;
    }
    bump_dereferenced(&mut wrapped);
    println!("option as_deref_mut = {:?}", wrapped.as_deref());
    let pinned = Some(Pin::new(Box::new(9)));
    println!("option pinned as_deref = {:?}", pinned.as_deref());
    let cow: Option<Cow<'_, [u8]>> = Some(Cow::Owned(vec![10, 11]));
    println!("option cow as_deref = {:?}", cow.as_deref());
    let mut vectors = Some(vec![1]);
    vectors.get_or_insert(vec![9]).push(2);
    for vector in vectors.iter_mut() {
        vector.push(3);
    }
    println!("option object lends = {vectors:?}");
    vectors.insert(vec![7]).push(8);
    println!("option object insert = {vectors:?}");
    let mut result: Result<Vec<u8>, Vec<u8>> = Ok(vec![1]);
    if let Ok(vector) = result.as_mut() {
        vector.push(2);
    }
    for vector in result.iter_mut() {
        vector.push(3);
    }
    println!("result object mut = {result:?}");
    let mut ok_object: Result<Vec<u8>, u8> = Ok(vec![4]);
    if let Ok(vector) = ok_object.as_mut() {
        vector.push(5);
    }
    let mut err_object: Result<u8, Vec<u8>> = Err(vec![6]);
    if let Err(vector) = err_object.as_mut() {
        vector.push(7);
    }
    println!("result mixed mut = {ok_object:?} {err_object:?}");
}
