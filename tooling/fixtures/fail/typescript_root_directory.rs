//@ backend: typescript
// A function of the standard library no JavaScript host has: none changes the root directory of
// the process it runs in.

pub fn rooted() -> bool {
    std::os::unix::fs::chroot("/").is_ok()
    //~^ ERROR rydshift: `std::os::unix::fs::chroot` is not supported
}
