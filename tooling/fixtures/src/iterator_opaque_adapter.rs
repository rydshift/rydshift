//! A standard iterator adapter can hold the concrete iterator hidden by `impl Iterator`.

fn values() -> impl Iterator<Item = i32> {
    [10, 20, 30].into_iter()
}

pub fn main() {
    for (index, value) in values().enumerate() {
        println!("{index} {value}");
    }
}
