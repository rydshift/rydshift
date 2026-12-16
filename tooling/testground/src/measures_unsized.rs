//! Covers: fixtures::unsized_measures.
//! The size and alignment generic code measures of a value it is handed whose type ends in a
//! trait object or a slice inside a struct; of a `Path`, an `OsStr` and a `CStr`, whose layouts
//! are rustc's of their bytes; and of a boxed `dyn Future`, the layout of the future it was made
//! of.

use std::alloc::Layout;
use std::ffi::{CStr, OsStr};
use std::fmt::Debug;
use std::future::Future;
use std::mem::{align_of_val, size_of_val};
use std::path::Path;
use std::pin::Pin;

struct Wrap<T: ?Sized> {
    turns: u8,
    value: T,
}

fn measured<T: ?Sized>(label: &str, value: &T) {
    let layout = Layout::for_value(value);
    println!(
        "{label}: {} {} {} {}",
        size_of_val(value),
        align_of_val(value),
        layout.size(),
        layout.align()
    );
}

fn forwarded<T: ?Sized>(label: &str, value: &T) {
    measured(label, value);
}

fn enclosed() {
    let small: &Wrap<dyn Debug> = &Wrap {
        turns: 1,
        value: 7_u8,
    };
    let wide: &Wrap<dyn Debug> = &Wrap {
        turns: 2,
        value: 7_u64,
    };
    let slice: &Wrap<[u32]> = &Wrap {
        turns: 3,
        value: [1, 2, 3],
    };
    let boxed: Box<Wrap<dyn Debug>> = Box::new(Wrap {
        turns: 4,
        value: [1_u16; 5],
    });
    measured("small", small);
    forwarded("wide", wide);
    measured("slice", slice);
    forwarded("boxed", &*boxed);
    println!(
        "{} {} {} {:?}",
        small.turns, wide.turns, slice.turns, &boxed.value
    );
}

fn texts() {
    let path = Path::new("some/where.txt");
    let os = OsStr::new("héllo");
    let c_text: &CStr = c"text";
    measured("path", path);
    measured("os str", os);
    measured("c str", c_text);
    forwarded("str", "héllo");
    println!(
        "{} {} {} {}",
        size_of_val(path),
        size_of_val(os),
        size_of_val(c_text),
        align_of_val(c_text)
    );
    println!("{:?}", Layout::for_value(Path::new("")));
}

fn futures() {
    let base = 3_u64;
    let plain: Pin<Box<dyn Future<Output = u8>>> = Box::pin(async { 7 });
    let captured: Pin<Box<dyn Future<Output = u64>>> = Box::pin(async move { base * 2 });
    println!("{} {}", size_of_val(&*plain), align_of_val(&*plain));
    println!("{} {}", size_of_val(&*captured), align_of_val(&*captured));
    measured("future", &*captured);
}

pub fn main() {
    enclosed();
    texts();
    futures();
}
