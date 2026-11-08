//! The parity suite's case of a library that makes strings with room to spare, whose capacity
//! only the package's binary reads: the build decides how strings are held once it has seen the
//! binary, and analyses the library again knowing it.

pub mod room_made;
