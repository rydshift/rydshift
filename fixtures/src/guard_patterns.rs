//! The pinned rustc treats a guard-pattern node as irrefutable and does not evaluate its
//! subpattern or condition.

fn is_one(value: Option<i32>) -> bool {
    matches!(
        value,
        Some(
            1 if {
            println!("condition evaluated");
            false
        },
        )
    )
}

pub fn main() {
    println!("{} {}", is_one(Some(2)), is_one(None));
}
