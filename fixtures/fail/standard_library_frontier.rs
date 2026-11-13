// Standard-library items no runtime models yet: the file system, and an allocator.

use std::fs::File;
use std::path::Path;

fn kept(file: File) -> File {
    //~^ ERROR rydshift: the type `std::fs::File` is not supported
    file
}

pub fn found() -> bool {
    Path::new("a/b").exists()
    //~^ ERROR rydshift: `std::path::Path::exists` is not supported
}

pub fn held(file: File) -> File {
    //~^ ERROR rydshift: the type `std::fs::File` is not supported
    kept(file)
}

// An allocator hands out raw memory, which neither output language lets a program address.
pub fn allocator<A: std::alloc::GlobalAlloc>(held: &A) -> &A {
    //~^ ERROR rydshift: trait `std::alloc::GlobalAlloc` is not supported
    held
}
