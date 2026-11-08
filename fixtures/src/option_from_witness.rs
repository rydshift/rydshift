//! The standard library's `From<T>` of `Option<T>` handed to generic code as a witness.

fn convert<Target: From<Source>, Source>(value: Source) -> Target {
    Target::from(value)
}

pub fn main() {
    let number: Option<u8> = convert(3_u8);
    let nested = convert::<Option<Option<u8>>, Option<u8>>(None);
    let text: Option<String> = convert(String::from("held"));
    println!("{number:?} {nested:?} {text:?}");
}
