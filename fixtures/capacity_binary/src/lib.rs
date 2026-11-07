//! A library that makes strings with room to spare, whose capacity only the package's binary
//! reads: the build decides how strings are held once it has seen the binary, and analyses the
//! library again knowing it. Each `pub mod` is a fixture module, as in `fixtures`.

pub mod roomy;
