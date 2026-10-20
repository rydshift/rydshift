// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XRPlaneSet`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlaneSet`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XrPlaneSet {
    _detected: (),
}

impl XrPlaneSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRPlaneSet"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_float_blend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_float_blend`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtFloatBlend {
    _detected: (),
}

impl ExtFloatBlend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EXT_float_blend"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpScriptTransform {
    _detected: (),
}

impl RtcRtpScriptTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RTCRtpScriptTransform"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransformer`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpScriptTransformer {
    _detected: (),
}

impl RtcRtpScriptTransformer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RTCRtpScriptTransformer"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransformer.generateKeyFrame`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.generateKeyFrame`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpScriptTransformerGenerateKeyFrame {
    _detected: (),
}

impl RtcRtpScriptTransformerGenerateKeyFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCRtpScriptTransformer.generateKeyFrame")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCTransformEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCTransformEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcTransformEvent {
    _detected: (),
}

impl RtcTransformEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RTCTransformEvent"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.makeXRCompatible`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.makeXRCompatible`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextMakeXrCompatible {
    _detected: (),
}

impl WebGl2RenderingContextMakeXrCompatible {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.makeXRCompatible")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextDrawingBufferFormat {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.drawingBufferFormat")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferColorSpace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferColorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextDrawingBufferColorSpace {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.drawingBufferColorSpace")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.unpackColorSpace`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGL2RenderingContext.unpackColorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebGl2RenderingContextUnpackColorSpace {
    _detected: (),
}

impl WebGl2RenderingContextUnpackColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.unpackColorSpace")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
