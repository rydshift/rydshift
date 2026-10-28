// The namespace `console`.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `console.assert`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.assert"))]
pub fn assert(scope: &Global) {
    match scope.absent {}
}

/// `console.assert`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.assert"))]
pub fn assert_with_condition(scope: &Global, condition: bool) {
    let _ = condition;
    match scope.absent {}
}

/// `console.assert`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.assert", variadic))]
pub fn assert_with_condition_and_data(scope: &Global, condition: bool, data: &[JsValue]) {
    let _ = (condition, data);
    match scope.absent {}
}

/// `console.clear`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.clear"))]
pub fn clear(scope: &Global) {
    match scope.absent {}
}

/// `console.debug`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.debug", variadic))]
pub fn debug(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.error`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.error", variadic))]
pub fn error(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.info`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.info", variadic))]
pub fn info(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.log`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.log", variadic))]
pub fn log(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.table`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.table"))]
pub fn table(scope: &Global) {
    match scope.absent {}
}

/// `console.table`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.table"))]
pub fn table_with_tabular_data(scope: &Global, tabular_data: &JsValue) {
    let _ = tabular_data;
    match scope.absent {}
}
/// `console.table`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.table"))]
pub fn table_with_tabular_data_and_properties(
    scope: &Global,
    tabular_data: &JsValue,
    properties: &[&str],
) {
    let _ = (tabular_data, properties);
    match scope.absent {}
}

/// `console.trace`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.trace", variadic))]
pub fn trace(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.warn`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.warn", variadic))]
pub fn warn(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.dir`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.dir"))]
pub fn dir(scope: &Global) {
    match scope.absent {}
}

/// `console.dir`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.dir"))]
pub fn dir_with_item(scope: &Global, item: &JsValue) {
    let _ = item;
    match scope.absent {}
}

/// `console.dir`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.dir"))]
pub fn dir_with_item_and_options(scope: &Global, item: &JsValue, options: &JsValue) {
    let _ = (item, options);
    match scope.absent {}
}

/// `console.dirxml`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.dirxml", variadic))]
pub fn dirxml(scope: &Global, data: &[JsValue]) {
    let _ = data;
    match scope.absent {}
}

/// `console.count`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.count"))]
pub fn count(scope: &Global) {
    match scope.absent {}
}

/// `console.count`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.count"))]
pub fn count_with_label(scope: &Global, label: &str) {
    let _ = label;
    match scope.absent {}
}

/// `console.countReset`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "console.countReset"))]
pub fn count_reset(scope: &Global) {
    match scope.absent {}
}
