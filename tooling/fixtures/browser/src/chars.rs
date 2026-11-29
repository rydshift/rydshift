//! A Rust character handed to the web, including a non-BMP scalar.

use rydshift::web::sys::Global;

#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.log"))]
fn log_char(scope: &Global, value: char) {
    let _ = (scope, value);
}

pub fn chars(scope: &Global) {
    log_char(scope, '😀');
}
