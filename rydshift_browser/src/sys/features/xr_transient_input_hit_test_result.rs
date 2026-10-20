// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRTransientInputHitTestResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRTransientInputHitTestResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrTransientInputHitTestResult {
    _detected: (),
}

impl XrTransientInputHitTestResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "XRTransientInputHitTestResult")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRRay`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRRay`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrRay {
    _detected: (),
}

impl XrRay {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRRay"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardChangeEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ClipboardChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardChangeEvent {
    _detected: (),
}

impl ClipboardChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ClipboardChangeEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardItem {
    _detected: (),
}

impl ClipboardItem {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "ClipboardItem"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem.presentationStyle`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.presentationStyle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardItemPresentationStyle {
    _detected: (),
}

impl ClipboardItemPresentationStyle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ClipboardItem.presentationStyle")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ClipboardItem.supports`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ClipboardItem.supports_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardItemSupports {
    _detected: (),
}

impl ClipboardItemSupports {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "ClipboardItem.supports"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Clipboard.read`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.read`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardRead {
    _detected: (),
}

impl ClipboardRead {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Clipboard.read"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Clipboard.readText`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.readText`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardReadText {
    _detected: (),
}

impl ClipboardReadText {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Clipboard.readText"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Clipboard.write`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Clipboard.write`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ClipboardWrite {
    _detected: (),
}

impl ClipboardWrite {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Clipboard.write"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGFEGaussianBlurElement.edgeMode`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.SVGFEGaussianBlurElement.edgeMode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgfeGaussianBlurElementEdgeMode {
    _detected: (),
}

impl SvgfeGaussianBlurElementEdgeMode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGFEGaussianBlurElement.edgeMode")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `SVGFEImageElement.crossOrigin`.
/// Shipped by Gecko, not by every engine (browser-compat-data `api.SVGFEImageElement.crossOrigin`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct SvgfeImageElementCrossOrigin {
    _detected: (),
}

impl SvgfeImageElementCrossOrigin {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "SVGFEImageElement.crossOrigin")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
