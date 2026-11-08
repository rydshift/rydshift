//! The compiler's own `Copy` of a closure, of a function pointer and of `!`, handed to generic
//! code bound by `Copy`.

fn twice<T: Copy>(value: T) -> (T, T) {
    (value, value)
}

pub fn main() {
    let offset = 4_u32;
    let add = move |value: u32| value + offset;
    let (first, second) = twice(add);
    println!("{} {}", first(1), second(2));
    let pointer: fn(u32) -> u32 = |value| value * 3;
    let (third, fourth) = twice(pointer);
    println!("{} {}", third(2), fourth(5));
}

#[expect(
    unreachable_code,
    clippy::diverging_sub_expression,
    reason = "the fixture hands `!` to generic code bound by `Copy`"
)]
pub fn panic_case_never_copied() {
    let _pair = twice(panic!("never copied"));
}
