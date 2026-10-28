// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `RTCDataChannel.onclosing`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDataChannel.closing_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDataChannelOnclosing {
    _detected: (),
}

impl RtcDataChannelOnclosing {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCDataChannel.onclosing")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDataChannel.priority`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.RTCDataChannel.priority`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDataChannelPriority {
    _detected: (),
}

impl RtcDataChannelPriority {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCDataChannel.priority")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDTMFSender.canInsertDTMF`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDTMFSender.canInsertDTMF`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcdtmfSenderCanInsertDtmf {
    _detected: (),
}

impl RtcdtmfSenderCanInsertDtmf {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCDTMFSender.canInsertDTMF")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCError`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCError`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcError {
    _detected: (),
}

impl RtcError {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "RTCError"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCError.httpRequestStatusCode`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCError.httpRequestStatusCode`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcErrorHttpRequestStatusCode {
    _detected: (),
}

impl RtcErrorHttpRequestStatusCode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCError.httpRequestStatusCode")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCErrorEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCErrorEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcErrorEvent {
    _detected: (),
}

impl RtcErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "RTCErrorEvent"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransform`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpScriptTransform {
    _detected: (),
}

impl RtcRtpScriptTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "RTCRtpScriptTransform"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransformer`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpScriptTransformer {
    _detected: (),
}

impl RtcRtpScriptTransformer {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "RTCRtpScriptTransformer")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpScriptTransformer.generateKeyFrame`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpScriptTransformer.generateKeyFrame`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpScriptTransformerGenerateKeyFrame {
    _detected: (),
}

impl RtcRtpScriptTransformerGenerateKeyFrame {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCRtpScriptTransformer.generateKeyFrame")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCTransformEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCTransformEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcTransformEvent {
    _detected: (),
}

impl RtcTransformEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "RTCTransformEvent"))]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
