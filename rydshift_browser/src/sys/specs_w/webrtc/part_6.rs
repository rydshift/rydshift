// What `webrtc` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RtcPeerConnectionIceErrorEvent {
    /// `new RTCPeerConnectionIceErrorEvent(..)`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.RTCPeerConnectionIceErrorEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "RTCPeerConnectionIceErrorEvent")
    )]
    pub fn new(
        scope: &Window,
        feature: crate::features::RtcPeerConnectionIceErrorEvent,
        type_: &str,
        event_init_dict: &RtcPeerConnectionIceErrorEventInit,
    ) -> RtcPeerConnectionIceErrorEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `RTCPeerConnectionIceErrorEvent.address`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.address`).
    #[cfg_attr(rydshift, rydshift::host(getter = "address"))]
    pub fn address(
        &self,
        feature: crate::features::RtcPeerConnectionIceErrorEventAddress,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCPeerConnectionIceErrorEvent.port`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.port`).
    #[cfg_attr(rydshift, rydshift::host(getter = "port"))]
    pub fn port(
        &self,
        feature: crate::features::RtcPeerConnectionIceErrorEventPort,
    ) -> Option<u16> {
        let _ = feature;
        match self.absent {}
    }

    /// `RTCPeerConnectionIceErrorEvent.url`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.url`).
    #[cfg_attr(rydshift, rydshift::host(getter = "url"))]
    pub fn url(&self) -> String {
        match self.absent {}
    }

    /// `RTCPeerConnectionIceErrorEvent.errorCode`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.errorCode`).
    #[cfg_attr(rydshift, rydshift::host(getter = "errorCode"))]
    pub fn error_code(&self) -> u16 {
        match self.absent {}
    }

    /// `RTCPeerConnectionIceErrorEvent.errorText`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCPeerConnectionIceErrorEvent.errorText`).
    #[cfg_attr(rydshift, rydshift::host(getter = "errorText"))]
    pub fn error_text(&self) -> String {
        match self.absent {}
    }
}

/// `RTCCertificate`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCCertificate).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCCertificate"))]
pub struct RtcCertificate {
    pub(in crate::sys) absent: Absent,
}

impl Clone for RtcCertificate {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcCertificate {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcCertificate {}

impl Handle for RtcCertificate {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcCertificate {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCCertificate"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl RtcCertificate {
    /// `RTCCertificate.expires`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "expires"))]
    pub fn expires(&self) -> u64 {
        match self.absent {}
    }

    /// `RTCCertificate.getFingerprints`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.RTCCertificate.getFingerprints`).
    #[cfg_attr(rydshift, rydshift::host(method = "getFingerprints"))]
    pub fn get_fingerprints(
        &self,
        feature: crate::features::RtcCertificateGetFingerprints,
    ) -> Vec<RtcDtlsFingerprint> {
        let _ = feature;
        match self.absent {}
    }
}

/// `RTCRtpSender`: [MDN](https://developer.mozilla.org/docs/Web/API/RTCRtpSender).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "RTCRtpSender"))]
pub struct RtcRtpSender {
    pub(in crate::sys) absent: Absent,
}

impl Clone for RtcRtpSender {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for RtcRtpSender {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for RtcRtpSender {}

impl Handle for RtcRtpSender {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for RtcRtpSender {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "RTCRtpSender"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
