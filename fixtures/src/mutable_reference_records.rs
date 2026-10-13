use std::collections::BTreeMap;

fn bump(value: &mut i32) -> &mut i32 {
    *value += 1;
    value
}

pub fn main() {
    let mut number = 4;
    let reference = &mut number;
    println!("{} {:?}", reference, reference);
    println!("{}", bump(&mut number));
    let mut ordered: BTreeMap<&str, i32> = BTreeMap::new();
    println!("{}", ordered.entry("b").or_insert(7));
    let mut text = String::from("a");
    let borrowed = &mut text;
    borrowed.push('b');
    println!("{borrowed} {}", borrowed.len());
}
