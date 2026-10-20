//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::Window;

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcPeerConnectionIceErrorEvent {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "RTCPeerConnectionIceErrorEvent")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent.address`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.address`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcPeerConnectionIceErrorEventAddress {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEventAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCPeerConnectionIceErrorEvent.address")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCPeerConnectionIceErrorEvent.port`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.port`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcPeerConnectionIceErrorEventPort {
    _detected: (),
}

impl RtcPeerConnectionIceErrorEventPort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCPeerConnectionIceErrorEvent.port")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCCertificate.getFingerprints`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCCertificate.getFingerprints`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcCertificateGetFingerprints {
    _detected: (),
}

impl RtcCertificateGetFingerprints {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCCertificate.getFingerprints")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpSender.transform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpSender.transform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcRtpSenderTransform {
    _detected: (),
}

impl RtcRtpSenderTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "RTCRtpSender.transform"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.getParameters`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.getParameters`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcRtpReceiverGetParameters {
    _detected: (),
}

impl RtcRtpReceiverGetParameters {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCRtpReceiver.getParameters")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.jitterBufferTarget`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.jitterBufferTarget`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcRtpReceiverJitterBufferTarget {
    _detected: (),
}

impl RtcRtpReceiverJitterBufferTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCRtpReceiver.jitterBufferTarget")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpReceiver.transform`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpReceiver.transform`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcRtpReceiverTransform {
    _detected: (),
}

impl RtcRtpReceiverTransform {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "RTCRtpReceiver.transform"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCRtpTransceiver.setCodecPreferences`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCRtpTransceiver.setCodecPreferences`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcRtpTransceiverSetCodecPreferences {
    _detected: (),
}

impl RtcRtpTransceiverSetCodecPreferences {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCRtpTransceiver.setCodecPreferences")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDtlsTransport.iceTransport`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.iceTransport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcDtlsTransportIceTransport {
    _detected: (),
}

impl RtcDtlsTransportIceTransport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCDtlsTransport.iceTransport")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCDtlsTransport.getRemoteCertificates`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCDtlsTransport.getRemoteCertificates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcDtlsTransportGetRemoteCertificates {
    _detected: (),
}

impl RtcDtlsTransportGetRemoteCertificates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCDtlsTransport.getRemoteCertificates")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcIceTransport {
    _detected: (),
}

impl RtcIceTransport {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RTCIceTransport"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.role`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.RTCIceTransport.role`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcIceTransportRole {
    _detected: (),
}

impl RtcIceTransportRole {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "RTCIceTransport.role"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.gatheringState`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.gatheringState`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcIceTransportGatheringState {
    _detected: (),
}

impl RtcIceTransportGatheringState {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.gatheringState")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getLocalCandidates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getLocalCandidates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcIceTransportGetLocalCandidates {
    _detected: (),
}

impl RtcIceTransportGetLocalCandidates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.getLocalCandidates")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getRemoteCandidates`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RTCIceTransport.getRemoteCandidates`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcIceTransportGetRemoteCandidates {
    _detected: (),
}

impl RtcIceTransportGetRemoteCandidates {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.getRemoteCandidates")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RTCIceTransport.getSelectedCandidatePair`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCIceTransport.getSelectedCandidatePair`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RtcIceTransportGetSelectedCandidatePair {
    _detected: (),
}

impl RtcIceTransportGetSelectedCandidatePair {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "RTCIceTransport.getSelectedCandidatePair")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
