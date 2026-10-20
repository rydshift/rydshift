// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `CSSSkewX`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewX`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssSkewX {
    _detected: (),
}

impl CssSkewX {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSSkewX"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSSkewY`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSSkewY`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssSkewY {
    _detected: (),
}

impl CssSkewY {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSSkewY"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSPerspective`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSPerspective`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssPerspective {
    _detected: (),
}

impl CssPerspective {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSPerspective"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSMatrixComponent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSMatrixComponent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssMatrixComponent {
    _detected: (),
}

impl CssMatrixComponent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSMatrixComponent"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CSSImageValue`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.CSSImageValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CssImageValue {
    _detected: (),
}

impl CssImageValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CSSImageValue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InteractionContentfulPaint`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.InteractionContentfulPaint`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InteractionContentfulPaint {
    _detected: (),
}

impl InteractionContentfulPaint {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "InteractionContentfulPaint"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceSoftNavigation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceSoftNavigation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceSoftNavigation {
    _detected: (),
}

impl PerformanceSoftNavigation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceSoftNavigation"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XMLHttpRequest.setPrivateToken`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XMLHttpRequest.setPrivateToken`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XmlHttpRequestSetPrivateToken {
    _detected: (),
}

impl XmlHttpRequestSetPrivateToken {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "XMLHttpRequest.setPrivateToken")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLightProbe`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightProbe`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrLightProbe {
    _detected: (),
}

impl XrLightProbe {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRLightProbe"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRLightEstimate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRLightEstimate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrLightEstimate {
    _detected: (),
}

impl XrLightEstimate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRLightEstimate"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLFencedFrameElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLFencedFrameElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlFencedFrameElement {
    _detected: (),
}

impl HtmlFencedFrameElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLFencedFrameElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FencedFrameConfig`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FencedFrameConfig`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FencedFrameConfig {
    _detected: (),
}

impl FencedFrameConfig {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FencedFrameConfig"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
