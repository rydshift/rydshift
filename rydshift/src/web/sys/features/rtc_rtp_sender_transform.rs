// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `RTCRtpSender.transform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.transform`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpSenderTransform {
    _detected: (),
}

impl RtcRtpSenderTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "RTCRtpSender.transform"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.getParameters`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.getParameters`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpReceiverGetParameters {
    _detected: (),
}

impl RtcRtpReceiverGetParameters {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCRtpReceiver.getParameters")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.jitterBufferTarget`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.jitterBufferTarget`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpReceiverJitterBufferTarget {
    _detected: (),
}

impl RtcRtpReceiverJitterBufferTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCRtpReceiver.jitterBufferTarget")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.transform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.transform`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpReceiverTransform {
    _detected: (),
}

impl RtcRtpReceiverTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCRtpReceiver.transform")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpTransceiver.setCodecPreferences`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpTransceiver.setCodecPreferences`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpTransceiverSetCodecPreferences {
    _detected: (),
}

impl RtcRtpTransceiverSetCodecPreferences {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCRtpTransceiver.setCodecPreferences")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDtlsTransport.iceTransport`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.iceTransport`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDtlsTransportIceTransport {
    _detected: (),
}

impl RtcDtlsTransportIceTransport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCDtlsTransport.iceTransport")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDtlsTransport.getRemoteCertificates`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.getRemoteCertificates`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDtlsTransportGetRemoteCertificates {
    _detected: (),
}

impl RtcDtlsTransportGetRemoteCertificates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCDtlsTransport.getRemoteCertificates")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDtlsTransport.onerror`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.error_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDtlsTransportOnerror {
    _detected: (),
}

impl RtcDtlsTransportOnerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "RTCDtlsTransport.onerror")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransport {
    _detected: (),
}

impl RtcIceTransport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "RTCIceTransport"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.role`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.RTCIceTransport.role`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcIceTransportRole {
    _detected: (),
}

impl RtcIceTransportRole {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "RTCIceTransport.role"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
