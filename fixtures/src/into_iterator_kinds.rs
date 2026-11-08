//! `IntoIterator` of mutable collections, results and boxed slices through a generic bound.

use std::collections::{BTreeMap, HashMap, VecDeque};

fn add_mut<'value, Iterable>(values: Iterable)
where
    Iterable: IntoIterator<Item = &'value mut i32>,
{
    for value in values {
        *value += 10;
    }
}

fn sum_shared<'value, Iterable>(values: Iterable) -> i32
where
    Iterable: IntoIterator<Item = &'value i32>,
{
    values.into_iter().copied().sum()
}

fn sum_owned<Iterable>(values: Iterable) -> i32
where
    Iterable: IntoIterator<Item = i32>,
{
    values.into_iter().sum()
}

#[expect(
    clippy::for_kv_map,
    reason = "the fixture exercises IntoIterator of mutable maps"
)]
pub fn main() {
    let mut vector = vec![1, 2];
    add_mut(&mut vector);
    println!("vec={vector:?}");

    let mut deque = VecDeque::from([3, 4]);
    add_mut(&mut deque);
    println!("deque={deque:?}");

    let mut tree = BTreeMap::from([(1, 5), (2, 6)]);
    for (_, value) in &mut tree {
        *value += 10;
    }
    println!("btree_map={tree:?}");

    let mut table = HashMap::from([(1, 7), (2, 8)]);
    for (_, value) in &mut table {
        *value += 10;
    }
    println!("hash_map={}", table.values().sum::<i32>());

    let ok: Result<i32, i32> = Ok(13);
    let error: Result<i32, i32> = Err(99);
    println!("result_owned={} {}", sum_owned(ok), sum_owned(error));

    let ok: Result<i32, i32> = Ok(14);
    let error: Result<i32, i32> = Err(98);
    println!("result_shared={} {}", sum_shared(&ok), sum_shared(&error));
    let mut ok: Result<i32, i32> = Ok(15);
    add_mut(&mut ok);
    println!("result_mut={ok:?}");

    let boxed: Box<[i32]> = vec![16, 17].into_boxed_slice();
    println!("box_owned={}", sum_owned(boxed));
    let boxed: Box<[i32]> = vec![18, 19].into_boxed_slice();
    println!("box_shared={}", sum_shared(&boxed));
}
