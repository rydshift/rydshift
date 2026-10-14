//! Collections hold options, options of options and units as values, and give each back as
//! the value it is.

use std::collections::{BTreeMap, HashMap, VecDeque};

pub fn main() {
    let mut scores: HashMap<&str, Option<u32>> = HashMap::new();
    scores.insert("ada", Some(3));
    scores.insert("bob", None);
    println!(
        "{:?} {:?} {:?}",
        scores.get("ada"),
        scores.get("bob"),
        scores.get("cy")
    );
    if let Some(slot) = scores.get_mut("bob") {
        *slot = Some(7);
    }
    println!("{:?}", scores.get("bob").copied().flatten());
    let nested: Vec<Option<Option<u8>>> = vec![None, Some(None), Some(Some(4))];
    for value in &nested {
        match value {
            None => println!("none"),
            Some(None) => println!("some none"),
            Some(Some(inner)) => println!("some some {inner}"),
        }
    }
    println!("{nested:?} {}", nested.iter().flatten().flatten().count());
    let units: Vec<Option<()>> = vec![Some(()), None, Some(())];
    println!(
        "{units:?} {}",
        units.iter().filter(|unit| unit.is_some()).count()
    );
    let mut ordered: BTreeMap<u8, Option<Option<&str>>> = BTreeMap::new();
    ordered.insert(2, Some(None));
    ordered.insert(1, Some(Some("one")));
    ordered.insert(3, None);
    println!("{ordered:?}");
    println!("{:?}", ordered.remove(&2));
    let mut queue: VecDeque<Option<i8>> = VecDeque::new();
    queue.push_back(None);
    queue.push_front(Some(-1));
    println!(
        "{:?} {:?} {:?}",
        queue.pop_back(),
        queue.pop_back(),
        queue.pop_back()
    );
}
