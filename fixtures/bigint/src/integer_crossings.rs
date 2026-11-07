//! Integers the runtime counts in numbers crossing into a program that holds them as bigints.

pub fn main() {
    let mut keyed = vec!["bbb", "a", "cc"];
    keyed.sort_by_key(|value| value.len());
    println!("{keyed:?}");

    let stepped: Vec<usize> = (0..10).step_by(3).collect();
    println!("{stepped:?}");

    let offsets: Vec<(usize, char)> = "aé€".char_indices().collect();
    println!("{offsets:?}");
}
