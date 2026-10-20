// A crate that uses two crates of one name and one version, from crates.io and from a path:
// both would be generated in the same directory.

//~? ERROR rydshift: two dependencies of the build are generated in `deps/either-1.15.0`: two crates `either` of one version

pub fn sides() -> String {
    let left: either::Either<u8, u8> = either::Either::Left(1);
    format!("{} {}", left.is_left(), local_either::side())
}
