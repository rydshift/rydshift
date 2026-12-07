// Standard-library items no runtime models yet: a running child, a file's owner, and an allocator.

use std::process::Child;

fn kept(child: Child) -> Child {
    //~^ ERROR rydshift: the type `std::process::Child` is not supported
    child
    //~^ ERROR rydshift: the type `std::process::Child` is not supported
}

pub fn owned() -> bool {
    std::os::unix::fs::chown("a/b", Some(0), None).is_ok()
    //~^ ERROR rydshift: `std::os::unix::fs::chown` is not supported
}

pub fn held(child: Child) -> Child {
    //~^ ERROR rydshift: the type `std::process::Child` is not supported
    kept(child)
    //~^ ERROR rydshift: the type `std::process::Child` is not supported
    //~^^ ERROR rydshift: the type `std::process::Child` is not supported
}

// An allocator hands out raw memory, which neither output language lets a program address.
pub fn allocator<A: std::alloc::GlobalAlloc>(held: &A) -> &A {
    //~^ ERROR rydshift: trait `std::alloc::GlobalAlloc` is not supported
    held
}
