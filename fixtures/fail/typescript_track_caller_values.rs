//@ backend: typescript
// A `#[track_caller]` function or method of a trait as a value: Rust hands it the location of
// each call, which a value made before the call cannot carry, unless it is called through a
// bound's `Fn` trait or made a function pointer.

#[track_caller]
fn tracked(value: u8) -> u8 {
    value
}

pub trait Measured {
    #[track_caller]
    fn measure(&self) -> u8;
}

impl Measured for u8 {
    fn measure(&self) -> u8 {
        *self
    }
}

pub fn held() -> u8 {
    let held = tracked; //~ ERROR rydshift: the TypeScript back end does not translate a `#[track_caller]` function as a value that is not called through a bound's `Fn` trait or as a function pointer
    held(1)
}

pub fn method() -> u8 {
    let measure = <u8 as Measured>::measure; //~ ERROR rydshift: the TypeScript back end does not translate a `#[track_caller]` method of a trait as a value
    measure(&2)
}
