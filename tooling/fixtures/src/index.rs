//! A module named as the file a library's root module is written to.

pub mod inner {
    pub fn value() -> u32 {
        41
    }
}

pub fn main() {
    println!("index {}", inner::value() + 1);
}
