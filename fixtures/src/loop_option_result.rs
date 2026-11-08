//! `Result` and a mutable borrow of `Option` are iterable as Rust defines them.

#[expect(
    for_loops_over_fallibles,
    reason = "the fixture holds iteration over `Result` and `&mut Option`"
)]
pub fn main() {
    for value in Ok::<i32, &str>(3) {
        println!("result {value}");
    }
    for value in Err::<i32, &str>("no value") {
        println!("unreached {value}");
    }

    let mut optional = Some(4);
    for value in &mut optional {
        *value += 1;
        println!("option {value}");
    }
    println!("after {optional:?}");
}
