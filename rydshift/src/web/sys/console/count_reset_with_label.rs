// The namespace `console`.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `console.countReset`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.countReset"))]
pub fn count_reset_with_label(scope: &Global, label: &str) {
    let _ = label;
    match scope.absent {}
}

/// `console.group`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.group", variadic))]
pub fn group(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.groupCollapsed`.
/// Baseline widely available.
#[cfg_attr(
    rydshift,
    rydshift_tool::web(namespace = "console.groupCollapsed", variadic)
)]
pub fn group_collapsed(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.groupEnd`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.groupEnd"))]
pub fn group_end(scope: &Global) {
    match scope.absent {}
}

/// `console.time`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.time"))]
pub fn time(scope: &Global) {
    match scope.absent {}
}

/// `console.time`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.time"))]
pub fn time_with_label(scope: &Global, label: &str) {
    let _ = label;
    match scope.absent {}
}

/// `console.timeLog`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.timeLog"))]
pub fn time_log(scope: &Global) {
    match scope.absent {}
}

/// `console.timeLog`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.timeLog"))]
pub fn time_log_with_label(scope: &Global, label: &str) {
    let _ = label;
    match scope.absent {}
}

/// `console.timeLog`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.timeLog", variadic))]
pub fn time_log_with_label_and_data(scope: &Global, label: &str, data: &[JsValue]) {
    let _ = (label, data);
    match scope.absent {}
}

/// `console.timeEnd`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.timeEnd"))]
pub fn time_end(scope: &Global) {
    match scope.absent {}
}
/// `console.timeEnd`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.timeEnd"))]
pub fn time_end_with_label(scope: &Global, label: &str) {
    let _ = label;
    match scope.absent {}
}
