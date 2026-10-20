//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, PushManager, PushSubscriptionOptions, Window, WorkerGlobalScope};

/// Proof that the scope has `XRPlane`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlane`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrPlane {
    _detected: (),
}

impl XrPlane {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRPlane"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRPlaneSet`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRPlaneSet`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrPlaneSet {
    _detected: (),
}

impl XrPlaneSet {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRPlaneSet"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_float_blend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_float_blend`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ExtFloatBlend {
    _detected: (),
}

impl ExtFloatBlend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "EXT_float_blend"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcRtpScriptTransform {
    _detected: (),
}

impl RtcRtpScriptTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RTCRtpScriptTransform"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransformer`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcRtpScriptTransformer {
    _detected: (),
}

impl RtcRtpScriptTransformer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RTCRtpScriptTransformer"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransformer.generateKeyFrame`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.generateKeyFrame`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcRtpScriptTransformerGenerateKeyFrame {
    _detected: (),
}

impl RtcRtpScriptTransformerGenerateKeyFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCRtpScriptTransformer.generateKeyFrame")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCTransformEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCTransformEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcTransformEvent {
    _detected: (),
}

impl RtcTransformEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RTCTransformEvent"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.makeXRCompatible`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.makeXRCompatible`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGl2RenderingContextMakeXrCompatible {
    _detected: (),
}

impl WebGl2RenderingContextMakeXrCompatible {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.makeXRCompatible")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferFormat`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferFormat`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGl2RenderingContextDrawingBufferFormat {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferFormat {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.drawingBufferFormat")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferColorSpace`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferColorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGl2RenderingContextDrawingBufferColorSpace {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.drawingBufferColorSpace")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.unpackColorSpace`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.WebGL2RenderingContext.unpackColorSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGl2RenderingContextUnpackColorSpace {
    _detected: (),
}

impl WebGl2RenderingContextUnpackColorSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.unpackColorSpace")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.drawingBufferStorage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGL2RenderingContext.drawingBufferStorage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGl2RenderingContextDrawingBufferStorage {
    _detected: (),
}

impl WebGl2RenderingContextDrawingBufferStorage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.drawingBufferStorage")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.texImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texImage2D`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGl2RenderingContextTexImage2D {
    _detected: (),
}

impl WebGl2RenderingContextTexImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.texImage2D")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WebGL2RenderingContext.texSubImage2D`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.WebGL2RenderingContext.texSubImage2D`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebGl2RenderingContextTexSubImage2D {
    _detected: (),
}

impl WebGl2RenderingContextTexSubImage2D {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WebGL2RenderingContext.texSubImage2D")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_multi_draw`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_multi_draw`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebglMultiDraw {
    _detected: (),
}

impl WebglMultiDraw {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "WEBGL_multi_draw"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushManager.supportedContentEncodings`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PushManager.supportedContentEncodings_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PushManagerSupportedContentEncodings {
    _detected: (),
}

impl PushManagerSupportedContentEncodings {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PushManager.supportedContentEncodings")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PushSubscriptionOptions.userVisibleOnly`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PushSubscriptionOptions.userVisibleOnly`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PushSubscriptionOptionsUserVisibleOnly {
    _detected: (),
}

impl PushSubscriptionOptionsUserVisibleOnly {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PushSubscriptionOptions.userVisibleOnly")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
