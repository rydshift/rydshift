//! A map asks the key it is given whether it is the stored one, but for `entry`, which asks the
//! stored key, as hashbrown's `rustc_entry` does. A key that says which side it is shows it.

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

struct Key {
    value: u8,
    label: &'static str,
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        println!("{} == {}", self.label, other.label);
        self.value == other.value
    }
}

impl Eq for Key {}

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.value.hash(state);
    }
}

fn key(label: &'static str) -> Key {
    Key { value: 1, label }
}

pub fn main() {
    let mut map = HashMap::new();
    map.insert(key("stored"), 10);
    println!("insert");
    println!("{:?}", map.insert(key("inserted"), 11));
    println!("get");
    println!("{:?}", map.get(&key("got")));
    println!("contains");
    println!("{}", map.contains_key(&key("asked")));
    println!("entry");
    *map.entry(key("entered")).or_insert(0) += 1;
    println!("remove");
    println!("{:?}", map.remove(&key("removed")));
    let mut set = HashSet::new();
    set.insert(key("member"));
    println!("set");
    println!("{}", set.contains(&key("sought")));
    println!("{}", set.insert(key("again")));
}
