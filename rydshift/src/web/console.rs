//! Writing to the console of the scope the program runs in, a message at a time.

use crate::web::sys::Global;

/// `console.log` of one message.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.log"))]
pub fn log(scope: &Global, message: &str) {
    let _ = (scope, message);
}

/// `console.info` of one message.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.info"))]
pub fn info(scope: &Global, message: &str) {
    let _ = (scope, message);
}

/// `console.warn` of one message.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.warn"))]
pub fn warn(scope: &Global, message: &str) {
    let _ = (scope, message);
}

/// `console.error` of one message.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.error"))]
pub fn error(scope: &Global, message: &str) {
    let _ = (scope, message);
}

/// `console.debug` of one message.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.debug"))]
pub fn debug(scope: &Global, message: &str) {
    let _ = (scope, message);
}
