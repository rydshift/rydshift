// The namespace `CSS`.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CSS.escape`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.escape"))]
pub fn escape(scope: &Window, ident: &str) -> String {
    let _ = ident;
    match scope.absent {}
}

/// `CSS.supports`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.supports"))]
pub fn supports_with_str_and_str(scope: &Window, property: &str, value: &str) -> bool {
    let _ = (property, value);
    match scope.absent {}
}

/// `CSS.supports`.
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.supports"))]
pub fn supports_with_str(scope: &Window, condition_text: &str) -> bool {
    let _ = condition_text;
    match scope.absent {}
}

/// `CSS.highlights`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSS.highlights_static`).
#[cfg_attr(rydshift, rydshift_tool::web(static_getter = "CSS.highlights"))]
pub fn highlights(
    scope: &Window,
    feature: crate::web::sys::features::CssHighlights,
) -> HighlightRegistry {
    let _ = feature;
    match scope.absent {}
}

/// `CSS.paintWorklet`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CSS.paintWorklet_static`).
#[cfg_attr(rydshift, rydshift_tool::web(static_getter = "CSS.paintWorklet"))]
pub fn paint_worklet(
    scope: &Window,
    feature: crate::web::sys::features::CssPaintWorklet,
) -> Worklet {
    let _ = feature;
    match scope.absent {}
}

/// `CSS.registerProperty`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.CSS.registerProperty_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.registerProperty"))]
pub fn register_property(
    scope: &Window,
    feature: crate::web::sys::features::CssRegisterProperty,
    definition: &PropertyDefinition,
) {
    let _ = (feature, definition);
    match scope.absent {}
}

/// `CSS.number`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.number_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.number"))]
pub fn number(
    scope: &Window,
    feature: crate::web::sys::features::CssNumber,
    value: f64,
) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.percent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.percent_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.percent"))]
pub fn percent(
    scope: &Window,
    feature: crate::web::sys::features::CssPercent,
    value: f64,
) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.cap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.cap_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.cap"))]
pub fn cap(scope: &Window, feature: crate::web::sys::features::CssCap, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.ch`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ch_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.ch"))]
pub fn ch(scope: &Window, feature: crate::web::sys::features::CssCh, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}
/// `CSS.em`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.em_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.em"))]
pub fn em(scope: &Window, feature: crate::web::sys::features::CssEm, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.ex`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ex_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.ex"))]
pub fn ex(scope: &Window, feature: crate::web::sys::features::CssEx, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.ic`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ic_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.ic"))]
pub fn ic(scope: &Window, feature: crate::web::sys::features::CssIc, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.lh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.lh_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.lh"))]
pub fn lh(scope: &Window, feature: crate::web::sys::features::CssLh, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.rcap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rcap_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.rcap"))]
pub fn rcap(
    scope: &Window,
    feature: crate::web::sys::features::CssRcap,
    value: f64,
) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.rch`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rch_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.rch"))]
pub fn rch(scope: &Window, feature: crate::web::sys::features::CssRch, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.rem`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rem_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.rem"))]
pub fn rem(scope: &Window, feature: crate::web::sys::features::CssRem, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.rex`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rex_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.rex"))]
pub fn rex(scope: &Window, feature: crate::web::sys::features::CssRex, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.ric`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.ric_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.ric"))]
pub fn ric(scope: &Window, feature: crate::web::sys::features::CssRic, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}

/// `CSS.rlh`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.rlh_static`).
#[cfg_attr(rydshift, rydshift_tool::web(namespace = "CSS.rlh"))]
pub fn rlh(scope: &Window, feature: crate::web::sys::features::CssRlh, value: f64) -> CssUnitValue {
    let _ = (feature, value);
    match scope.absent {}
}
