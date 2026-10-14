// Generic items the IR has no form for: a type alias with a const parameter, and a bound by a
// standard trait the runtime has no record of.

pub type Bytes<const N: usize> = [u8; N];
//~^ ERROR rydshift: const-generic type aliases are not supported

pub fn keep<T: std::borrow::Borrow<str>>(value: T) -> T {
    //~^ ERROR rydshift: trait `std::borrow::Borrow` is not supported
    value
}
