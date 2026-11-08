// Standard-library items no runtime models yet: `io::Read` and a path of the operating system.

use std::io::Read;
use std::path::PathBuf;

fn read_all<R: Read>(reader: &mut R) -> usize {
    //~^ ERROR rydshift: trait `std::io::Read` is not supported
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).unwrap_or(0)
    //~^ ERROR rydshift: `std::io::Read::read_to_end` is not supported
}

fn named(path: PathBuf) -> usize {
    //~^ ERROR rydshift: the type `std::path::PathBuf` is not supported
    path.as_os_str().len()
    //~^ ERROR rydshift: `std::ffi::OsStr::len` is not supported
}

pub fn called() -> usize {
    let mut input: &[u8] = b"abc";
    read_all(&mut input) + named(PathBuf::from("a/b"))
    //~^ ERROR rydshift: the type `std::path::PathBuf` is not supported
    //~^^ ERROR rydshift: the type `std::ffi::OsStr` is not supported
}
