// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionIceErrorEvent {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "RTCPeerConnectionIceErrorEvent")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent.address`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.address`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionIceErrorEventAddress {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEventAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCPeerConnectionIceErrorEvent.address")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent.port`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.port`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcPeerConnectionIceErrorEventPort {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEventPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCPeerConnectionIceErrorEvent.port")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCCertificate.getFingerprints`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCCertificate.getFingerprints`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcCertificateGetFingerprints {
    _detected: (),
}

impl RtcCertificateGetFingerprints {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCCertificate.getFingerprints")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpSender.transform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.transform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpSenderTransform {
    _detected: (),
}

impl RtcRtpSenderTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "RTCRtpSender.transform"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.getParameters`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.getParameters`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpReceiverGetParameters {
    _detected: (),
}

impl RtcRtpReceiverGetParameters {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCRtpReceiver.getParameters")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.jitterBufferTarget`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.jitterBufferTarget`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpReceiverJitterBufferTarget {
    _detected: (),
}

impl RtcRtpReceiverJitterBufferTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCRtpReceiver.jitterBufferTarget")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.transform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.transform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpReceiverTransform {
    _detected: (),
}

impl RtcRtpReceiverTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "RTCRtpReceiver.transform"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpTransceiver.setCodecPreferences`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpTransceiver.setCodecPreferences`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcRtpTransceiverSetCodecPreferences {
    _detected: (),
}

impl RtcRtpTransceiverSetCodecPreferences {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCRtpTransceiver.setCodecPreferences")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDtlsTransport.iceTransport`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.iceTransport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RtcDtlsTransportIceTransport {
    _detected: (),
}

impl RtcDtlsTransportIceTransport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCDtlsTransport.iceTransport")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
