//! A slice's partition point probes elements in Rust's exact sequence.

pub fn main() {
    let values = [1, 2, 3, 4, 5, 6];
    let mut compared = Vec::new();
    let point = values.partition_point(|value| {
        compared.push(*value);
        *value < 4
    });
    println!("{point} {compared:?}");

    println!("empty {}", [0i32; 0].partition_point(|_| true));
}
