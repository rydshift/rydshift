//! A function pointer's identity where generic code holds it: in a vector and an option, compared
//! by generic code bounded by `PartialEq`, given back by generic code and compared with the
//! caller's, and cast to an address after each. Hashing and ordering one, which Rust does by an
//! address the linker lays out, is rejected (`fail/function_pointer_keys`).

fn doubled(value: i32) -> i32 {
    value * 2
}

fn tripled(value: i32) -> i32 {
    value * 3 + 1
}

fn equal<T: PartialEq>(left: T, right: T) -> bool {
    left == right
}

fn first<T: Copy>(values: &[T]) -> Option<T> {
    values.first().copied()
}

fn returned<F: Fn(i32) -> i32>(function: F) -> F {
    function
}

fn applied<F: Fn(i32) -> i32>(function: &F, value: i32) -> i32 {
    function(value)
}

#[expect(
    unpredictable_function_pointer_comparisons,
    reason = "the fixture holds function-pointer identity"
)]
#[expect(
    clippy::useless_vec,
    reason = "the fixture holds the pointers in a vector, which generic code holds"
)]
fn in_vector() {
    let function: fn(i32) -> i32 = doubled;
    let other: fn(i32) -> i32 = tripled;
    let held = vec![function, function, other];
    println!(
        "{} {} {} {}",
        held[0] == held[1],
        held[0] == held[2],
        std::ptr::fn_addr_eq(held[0], held[1]),
        held[1] as usize == function as usize
    );
    println!(
        "{} {} {}",
        held.iter().filter(|each| **each == function).count(),
        held.contains(&other),
        held.iter().position(|each| *each == other).unwrap_or(9)
    );
}

#[expect(
    unpredictable_function_pointer_comparisons,
    reason = "the fixture holds function-pointer identity"
)]
fn in_option() {
    let function: fn(i32) -> i32 = doubled;
    let held = Some(function);
    let other: Option<fn(i32) -> i32> = Some(tripled);
    println!(
        "{} {} {}",
        held == Some(function),
        held == other,
        held.map(|each| each as usize) == Some(function as usize)
    );
}

#[expect(
    unpredictable_function_pointer_comparisons,
    reason = "the fixture holds function-pointer identity"
)]
fn through_generics() {
    let function: fn(i32) -> i32 = doubled;
    let other: fn(i32) -> i32 = tripled;
    println!(
        "{} {} {}",
        equal(function, function),
        equal(function, other),
        equal(Some(other), Some(other))
    );
    let given = first(&[function, other]);
    println!(
        "{} {} {}",
        given == Some(function),
        given.is_some_and(|each| std::ptr::fn_addr_eq(each, function)),
        given.map_or(0, |each| each(5))
    );
    let back = returned(function);
    println!(
        "{} {} {} {}",
        back == function,
        back == other,
        applied(&back, 4),
        [3, 4].map(back).iter().sum::<i32>()
    );
}

pub fn main() {
    in_vector();
    in_option();
    through_generics();
}
