//! A type's own `fmt::Pointer`, which `{:p}` writes through, with its spec, in generic code too.

use std::fmt;

struct Handle(u32);

impl fmt::Pointer for Handle {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = format!("handle@{:#x}", self.0);
        formatter.pad(&text)
    }
}

fn shown<T: fmt::Pointer>(value: &T) -> String {
    format!("[{0:p}] [{0:>16p}] [{0:<14p}]", *value)
}

pub fn main() {
    let handle = Handle(255);
    println!("{handle:p}");
    println!("{}", shown(&handle));
}
