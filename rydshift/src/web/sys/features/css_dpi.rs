// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSS.dpi`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dpi_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssDpi {
    _detected: (),
}

impl CssDpi {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_static = "CSS.dpi"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dpcm`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dpcm_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssDpcm {
    _detected: (),
}

impl CssDpcm {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_static = "CSS.dpcm"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.dppx`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.dppx_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssDppx {
    _detected: (),
}

impl CssDppx {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_static = "CSS.dppx"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSS.fr`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSS.fr_static`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssFr {
    _detected: (),
}

impl CssFr {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_static = "CSS.fr"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `RequestDeviceOptions.exclusionFilters`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Bluetooth.requestDevice.options_exclusionFilters_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RequestDeviceOptionsExclusionFilters {
    _detected: (),
}

impl RequestDeviceOptionsExclusionFilters {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"requestDevice"}},"leading":[],"route":[{"member":"exclusionFilters","before":[["acceptAllDevices","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::Bluetooth) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `CSSStyleSheetInit.baseURL`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.CSSStyleSheet.CSSStyleSheet.options_baseURL_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssStyleSheetInitBaseUrl {
    _detected: (),
}

impl CssStyleSheetInitBaseUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Constructor":{"interface":"CSSStyleSheet"}},"leading":[],"route":[{"member":"baseURL","before":[]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope takes `KeyframeEffectOptions.iterationComposite`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Element.animate.options_iterationComposite_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeEffectOptionsIterationComposite {
    _detected: (),
}

impl KeyframeEffectOptionsIterationComposite {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"animate"}},"leading":["Null"],"route":[{"member":"iterationComposite","before":[["delay","Undefined"],["direction","Undefined"],["duration","Undefined"],["easing","Undefined"],["endDelay","Undefined"],["fill","Undefined"],["iterationStart","Undefined"],["iterations","Undefined"],["playbackRate","Undefined"],["composite","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::Element) -> Option<Self> {
        match target.absent {}
    }
}

/// Proof that the scope takes `KeyframeAnimationOptions.rangeEnd`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.animate.options_rangeEnd_parameter`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct KeyframeAnimationOptionsRangeEnd {
    _detected: (),
}

impl KeyframeAnimationOptionsRangeEnd {
    /// The token, if `target`'s engine takes it there.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(
            detect_arguments = r#"[{"call":{"Method":{"member":"animate"}},"leading":["Null"],"route":[{"member":"rangeEnd","before":[["delay","Undefined"],["direction","Undefined"],["duration","Undefined"],["easing","Undefined"],["endDelay","Undefined"],["fill","Undefined"],["iterationStart","Undefined"],["iterations","Undefined"],["playbackRate","Undefined"],["composite","Undefined"],["iterationComposite","Undefined"],["pseudoElement","Undefined"],["id","Undefined"]]}],"value":null,"trailing":0}]"#
        )
    )]
    pub fn detect(target: &crate::web::sys::Element) -> Option<Self> {
        match target.absent {}
    }
}
