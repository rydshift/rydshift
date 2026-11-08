//! A tuple crosses to the web as an array of its parts and back, and a 128-bit integer as a
//! `bigint`, which one past its width is a panic as it comes back.

use rydshift::web::sys::Global;

pub enum Absent {}

#[cfg_attr(rydshift, rydshift_tool::web(function))]
pub struct JsFunction {
    pub absent: Absent,
}

#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.log"))]
fn log_pair(scope: &Global, pair: (u32, &str), nested: ((i64, char), bool)) {
    let _ = (scope, pair, nested);
}

#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.log"))]
fn log_wide(scope: &Global, signed: i128, unsigned: u128) {
    let _ = (scope, signed, unsigned);
}

#[cfg_attr(rydshift, rydshift_tool::web(runtime = "callback"))]
fn callback_of_pair(scope: &Global, closure: Box<dyn FnMut((u64, String), u128)>) -> JsFunction {
    let _ = (scope, closure);
    unreachable!()
}

pub fn tuples_and_bigints(scope: &Global) -> JsFunction {
    log_pair(scope, (7, "seven"), ((-1, '😀'), true));
    log_wide(scope, i128::MIN, u128::MAX);
    callback_of_pair(
        scope,
        Box::new(|(number, text), wide| {
            let _ = (number, text, wide);
        }),
    )
}
